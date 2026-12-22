use std::error::Error;
use std::process::ExitCode;

use aurugo::Args;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args = match Args::parse(&args) {
        Ok(args) => args,
        Err(usage) => {
            eprintln!("{usage}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", args.input.display());
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Box<dyn Error>> {
    let source = std::fs::read_to_string(&args.input)?;
    let go = aurugo::transpile(&args.package, &source)?;
    if let Some(outdir) = args.output.parent() {
        std::fs::create_dir_all(outdir)?;
    }
    Ok(std::fs::write(&args.output, go)?)
}
