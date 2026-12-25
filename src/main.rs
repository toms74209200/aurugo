use std::error::Error;
use std::ffi::OsString;
use std::io::ErrorKind::{NotADirectory, NotFound};
use std::panic::resume_unwind;
use std::path::Path;
use std::process::ExitCode;

use aurugo::{Args, GoFileName, Root, Translation};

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

fn run(args: &Args) -> Result<(), Box<dyn Error + Send + Sync>> {
    let at = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    let input = &args.input;
    let source = std::fs::read_to_string(input).map_err(|error| at(input, error))?;
    let translation =
        aurugo::transpile(args, &source, |path| match std::fs::read_to_string(path) {
            Ok(source) => Ok(Some(source)),
            Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Ok(None),
            Err(error) => Err(Box::<dyn Error + Send + Sync>::from(at(path, error))),
        })?;
    write(args, translation).map_err(|error| at(input, error))?;
    Ok(())
}

fn write(args: &Args, translation: Translation) -> std::io::Result<()> {
    let outdir = &args.outdir;
    std::fs::create_dir_all(outdir)?;
    let directory = Path::new(".").join(args.input.with_file_name(""));
    let directory = std::fs::canonicalize(directory)?;
    let root = Root::new(&args.name, &directory, &std::fs::canonicalize(outdir)?);
    let files = translation.files(&root);
    let staging = outdir.join(format!(".aurugo-{}", std::process::id()));
    std::fs::create_dir(&staging)?;
    let written = replace(outdir, &staging, &files);
    aurugo::after_clean_up(written, std::fs::remove_dir_all(&staging))
}

fn replace(outdir: &Path, staging: &Path, files: &[(GoFileName, String)]) -> std::io::Result<()> {
    for (name, go) in files {
        std::fs::write(staging.join(name), go)?;
    }
    for (name, _) in files {
        std::fs::rename(staging.join(name), outdir.join(name))?;
    }
    Ok(())
}
