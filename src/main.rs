use std::error::Error;
use std::ffi::OsString;
use std::fmt::Display;
use std::io::ErrorKind::{NotADirectory, NotFound};
use std::panic::resume_unwind;
use std::path::Path;
use std::process::ExitCode;

use aurugo::{Args, Found, Plan, Root, Translation};

type Failure = Box<dyn Error + Send + Sync>;

const STACK_SIZE: usize = 1 << 30;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let args = match Args::parse(&args) {
        Ok(args) => args,
        Err(usage) => {
            eprintln!("{usage}");
            return ExitCode::from(2);
        }
    };

    let translated = std::thread::scope(|scope| {
        let worker = std::thread::Builder::new().stack_size(STACK_SIZE);
        let translation = worker.spawn_scoped(scope, || run(&args))?;
        translation
            .join()
            .unwrap_or_else(|panic| resume_unwind(panic))
    });
    match translated {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Failure> {
    let at = |path: &Path, error: &dyn Display| {
        let text = format!("{}: {error}", path.display());
        Failure::from(text)
    };
    let input = &args.input;
    let source = std::fs::read_to_string(input).map_err(|error| at(input, &error))?;
    let translation =
        aurugo::transpile(args, &source, |path| match std::fs::read_to_string(path) {
            Ok(source) => Ok(Some(source)),
            Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Ok(None),
            Err(error) => Err(at(path, &error)),
        })?;
    write(args, translation).map_err(|error| at(input, &error))
}

fn write(args: &Args, translation: Translation) -> Result<(), Failure> {
    let outdir = &args.outdir;
    std::fs::create_dir_all(outdir)?;
    let directory = Path::new(".").join(args.input.with_file_name(""));
    let directory = std::fs::canonicalize(directory)?;
    let root = Root::new(
        &args.input_name,
        &directory,
        &std::fs::canonicalize(outdir)?,
    );
    let present = std::fs::read_dir(outdir)?.map(|entry| Ok(entry?.file_name()));
    let present = present.collect::<std::io::Result<Vec<OsString>>>()?;
    let plan = translation.plan(&root, present, |name| {
        let path = outdir.join(name);
        look(&path).map_err(|error| Failure::from(format!("{}: {error}", path.display())))
    })?;

    let staging = outdir.join(format!(".aurugo-{}", std::process::id()));
    std::fs::create_dir(&staging)?;
    let written = replace(outdir, &staging, &plan);
    aurugo::after_clean_up(written, std::fs::remove_dir_all(&staging))?;
    Ok(())
}

fn look(path: &Path) -> std::io::Result<Found> {
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => std::fs::read(path).map(Found::File),
        Ok(_) => Ok(Found::Other),
        Err(error) if error.kind() == NotFound => Ok(Found::Nothing),
        Err(error) => Err(error),
    }
}

fn replace(outdir: &Path, staging: &Path, plan: &Plan) -> std::io::Result<()> {
    for (name, go) in &plan.written {
        std::fs::write(staging.join(name), go)?;
    }
    for (name, _) in &plan.written {
        std::fs::rename(staging.join(name), outdir.join(name))?;
    }
    for name in &plan.removed {
        std::fs::remove_file(outdir.join(name))?;
    }
    Ok(())
}
