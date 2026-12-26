use std::collections::BTreeSet;
use std::error::Error;
use std::ffi::OsString;
use std::fmt::Display;
use std::io::ErrorKind::{NotADirectory, NotFound};
use std::panic::resume_unwind;
use std::path::Path;
use std::process::ExitCode;

use aurugo::{Args, Found, Plan, Refusal, Root, Translation, Usage};

enum Failure {
    Usage(Usage),
    Reason(Reason),
}

type Reason = Box<dyn Error + Send + Sync>;

impl From<Usage> for Failure {
    fn from(usage: Usage) -> Self {
        Failure::Usage(usage)
    }
}

impl From<Refusal> for Failure {
    fn from(refusal: Refusal) -> Self {
        Failure::Reason(refusal.into())
    }
}

const STACK_SIZE: usize = 1 << 30;

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let translated = std::thread::scope(|scope| {
        let worker = std::thread::Builder::new().stack_size(STACK_SIZE);
        let translation = worker.spawn_scoped(scope, || run(&args));
        let translation = translation.map_err(|error| Failure::Reason(error.into()))?;
        translation
            .join()
            .unwrap_or_else(|panic| resume_unwind(panic))
    });
    match translated {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(usage)) => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
        Err(Failure::Reason(reason)) => {
            eprintln!("{reason}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[OsString]) -> Result<(), Failure> {
    let args = &Args::parse(args)?;
    let at = |path: &Path, error: &dyn Display| {
        let text = format!("{}: {error}", path.display());
        Failure::Reason(text.into())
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

fn write(args: &Args, translation: Translation) -> Result<(), Reason> {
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
    let present = present.collect::<std::io::Result<BTreeSet<OsString>>>()?;
    let plan = translation.plan(&root, present, |name| {
        let path = outdir.join(name);
        look(&path).map_err(|error| Reason::from(format!("{}: {error}", path.display())))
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
