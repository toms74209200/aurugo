#[derive(Debug)]
enum Failure {
    Empty,
    Unknown(String),
    TooMany { words: usize, limit: Option<u8> },
}

fn checked(word: Option<String>, more: usize) -> Result<String, Failure> {
    let word = word.ok_or(Failure::Empty)?;
    if more > 1 {
        return Err(Failure::TooMany {
            words: more,
            limit: Some(1),
        });
    }
    if word == "known" {
        Ok(word)
    } else {
        Err(Failure::Unknown(word))
    }
}

fn main() -> Result<(), Failure> {
    let mut args = std::env::args();
    args.next();
    let word = args.next();
    let more = args.collect::<Vec<String>>().len();
    print!("started, ");
    let word = checked(word, more)?;
    println!("found {word}");
    Ok(())
}
