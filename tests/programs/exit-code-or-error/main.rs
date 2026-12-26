use std::process::{self, ExitCode};

fn code(words: &[String]) -> Result<ExitCode, String> {
    if words.len() < 2 {
        return Err("no word".to_string());
    }
    if words[1] == "exit" {
        println!("exit at once");
        process::exit(7);
    }
    if words[1] == "none" {
        return Ok(ExitCode::SUCCESS);
    }
    let length = words[1].len() as u8;
    Ok(ExitCode::from(length))
}

pub(crate) fn main() -> Result<process::ExitCode, String> {
    let words: Vec<String> = std::env::args().collect();
    let code = code(&words)?;
    println!("a word");
    Ok(code)
}
