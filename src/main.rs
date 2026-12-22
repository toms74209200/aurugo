use std::fs;
use std::path::Path;
use std::process::ExitCode;

use aurugo::{CrateOutput, Module};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let harness_out = args
        .iter()
        .position(|a| a == "--fidelity-harness")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let args: Vec<String> = if harness_out.is_some() {
        let i = args.iter().position(|a| a == "--fidelity-harness").unwrap();
        let mut a = args.clone();
        a.drain(i..i + 2);
        a
    } else {
        args
    };
    let harness_out = harness_out.as_deref();
    let (inputs, outdir) = match split_args(&args) {
        Some(x) => x,
        None => {
            eprintln!("Usage: aurugo <file.rs>... [-o <outdir>]");
            return ExitCode::FAILURE;
        }
    };
    let modules = match read_modules(inputs) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let output = match aurugo::transpile_crate(&modules) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(dir) = harness_out {
        match aurugo::fidelity_plan(&modules, 200) {
            Ok(plan) => {
                if let Err(e) = fs::write(dir, &plan.harness) {
                    eprintln!("failed to write harness: {e}");
                    return ExitCode::FAILURE;
                }
                eprintln!("fidelity coverage: {} function(s)", plan.covered.len());
                for p in &plan.covered {
                    eprintln!("  covered: {p}");
                }
                for (name, why) in &plan.skipped {
                    eprintln!("  skipped: {name} ({why})");
                }
            }
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }
    report_substitutions(&output);
    match outdir {
        Some(dir) => {
            if let Err(e) = write_outputs(dir, &output) {
                eprintln!("failed to write output: {e}");
                return ExitCode::FAILURE;
            }
        }
        None => {
            for (name, content) in &output.files {
                println!("// ==== {name} ====");
                print!("{content}");
            }
        }
    }
    ExitCode::SUCCESS
}

fn split_args(args: &[String]) -> Option<(&[String], Option<&str>)> {
    if let Some(pos) = args.iter().position(|a| a == "-o") {
        let dir = args.get(pos + 1)?;
        let inputs = &args[..pos];
        if inputs.is_empty() {
            return None;
        }
        return Some((inputs, Some(dir.as_str())));
    }
    match args {
        [] => None,
        [input] => Some((std::slice::from_ref(input), None)),
        [input, dir] if !dir.ends_with(".rs") => {
            Some((std::slice::from_ref(input), Some(dir.as_str())))
        }
        many => Some((many, None)),
    }
}

fn read_modules(inputs: &[String]) -> Result<Vec<Module>, String> {
    inputs
        .iter()
        .map(|input| {
            let source =
                fs::read_to_string(input).map_err(|e| format!("failed to read {input}: {e}"))?;
            let name = Path::new(input)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("out")
                .to_string();
            let rust_path = rust_module_path(input);
            Ok(Module {
                name,
                rust_path,
                source,
            })
        })
        .collect()
}

fn rust_module_path(input: &str) -> String {
    let path = Path::new(input);
    let mut parts = vec!["cashyyc".to_string()];
    let mut segments: Vec<String> = Vec::new();
    for c in path.components() {
        let seg = c.as_os_str().to_string_lossy().to_string();
        segments.push(seg);
    }
    let start = segments.iter().position(|s| s == "src");
    let start = match start {
        Some(i) => i + 1,
        None => return String::new(),
    };
    for seg in &segments[start..] {
        parts.push(seg.trim_end_matches(".rs").to_string());
    }
    parts.join("::")
}

fn report_substitutions(output: &CrateOutput) {
    if output.substitutions.is_empty() {
        return;
    }
    eprintln!("test-support substitutions applied:");
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for s in &output.substitutions {
        let key = (s.module.as_str(), s.rust_name);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        eprintln!(
            "  {}: {} -> {}\n      {}",
            s.module,
            s.rust_name,
            s.go_name,
            s.reason.split_whitespace().collect::<Vec<_>>().join(" ")
        );
    }
}

fn write_outputs(dir: &str, output: &CrateOutput) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    for (name, content) in &output.files {
        fs::write(format!("{dir}/{name}"), content)?;
    }
    Ok(())
}
