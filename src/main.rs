use std::error::Error;
use std::ffi::OsString;
use std::panic::resume_unwind;
use std::path::Path;
use std::process::ExitCode;

use aurugo::{Args, GoFileName};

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
            eprintln!("{}: {error}", args.input.display());
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Box<dyn Error + Send + Sync>> {
    let source = std::fs::read_to_string(&args.input)?;
    let files = aurugo::transpile(&args.package, &args.file, &source)?;
    std::fs::create_dir_all(&args.outdir)?;
    let staging = args.outdir.join(format!(".aurugo-{}", std::process::id()));
    std::fs::create_dir(&staging)?;
    let written = replace(&args.outdir, &staging, &files);
    std::fs::remove_dir_all(&staging)?;
    Ok(written?)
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
