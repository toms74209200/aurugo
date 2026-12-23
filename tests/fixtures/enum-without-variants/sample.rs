#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Never {}

pub struct Failure {
    pub cause: Never,
    pub code: u8,
}

pub enum Step {
    Done(u8),
    Broken(Never),
}

impl Never {
    fn into_text(self) -> String {
        match self {}
    }

    fn code(&self) -> u8 {
        match *self {}
    }
}

fn always(value: Result<u8, Never>) -> u8 {
    match value {
        Ok(n) => n,
        Err(never) => match never {},
    }
}

fn code_of(step: &Step) -> u8 {
    match step {
        Step::Done(n) => *n,
        Step::Broken(never) => never.code(),
    }
}

fn of_failure(failure: Option<Failure>) -> u8 {
    match failure {
        Some(Failure { code: 1, .. }) => 1,
        Some(Failure { cause, .. }) => {
            match cause {}
        }
        None => 2,
    }
}

fn text(value: Result<u8, Never>) -> String {
    match value {
        Ok(n) if n > 1 => "more".to_string(),
        Ok(_) => "one".to_string(),
        Err(never) => never.into_text(),
    }
}

fn find(end: Option<Never>) -> bool {
    for _ in 0..2 {
        match end {
            Some(never) => match never {},
            None => {}
        }
    }
    end == None
}

fn only(value: Result<u8, Never>) -> u8 {
    let Ok(n) = value;
    n + match value {
        Ok(n) => n,
    }
}

fn made(code: u8) -> Never {
    println!("made {code}");
    panic!("made")
}

fn after(code: u8) -> u8 {
    if code == 0 {
        match made(code) {}
    }
    code
}

pub fn all() {
    println!("{} {}", only(Ok(5)), after(1));
    println!("{} {}", always(Ok(3)), code_of(&Step::Done(4)));
    println!("{} {} {}", of_failure(None), text(Ok(1)), text(Ok(2)));
    println!("{}", find(None));
}
