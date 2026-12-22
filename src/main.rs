use std::error::Error;
use std::ffi::OsString;
use std::panic::resume_unwind;
use std::process::ExitCode;

use aurugo::Args;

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
    let go = aurugo::transpile(&args.package, &source)?;
    std::fs::create_dir_all(&args.outdir)?;
    Ok(std::fs::write(args.outdir.join(&args.file), go)?)
}
