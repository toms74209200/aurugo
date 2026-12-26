use std::process::ExitCode;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Outcome {
    code: ExitCode,
    count: u8,
}

fn code_of(count: u8) -> ExitCode {
    match count {
        0 => ExitCode::SUCCESS,
        1 => ExitCode::FAILURE,
        2 => ExitCode::default(),
        _ => ExitCode::from(count * 40),
    }
}

fn last(outcomes: &[Outcome]) -> &ExitCode {
    &outcomes[outcomes.len() - 1].code
}

fn main() -> ExitCode {
    let count = std::env::args().map(|_| 1).sum::<u8>() - 1;
    let outcome = Outcome {
        code: code_of(count),
        count,
    };
    let outcomes = vec![Outcome::default(), outcome];
    println!("{:?} {:#?}", outcomes[0], outcome.code);
    println!("{}", outcomes[0] == outcomes[1]);
    println!("{}", *last(&outcomes) == ExitCode::SUCCESS);
    if count == 4 {
        return ExitCode::from(255);
    }
    *last(&outcomes)
}
