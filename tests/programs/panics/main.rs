fn tenth(numbers: &[u8]) -> u8 {
    numbers[9]
}

fn doubled(pair: (u8, u8)) -> u8 {
    match pair {
        (n, _) | (_, n) if n * 2 > 100 => n,
        _ => 0,
    }
}

fn fail(word: &str) -> Result<u8, String> {
    match word {
        "index" => Ok(tenth(&vec![1, 2])),
        "overflow" => Ok(tenth(&vec![200; 10]) + 100),
        "guard" => Ok(doubled((7, 200))),
        "unwrap" => Err("a failure".to_string()),
        _ => panic!("no such word: {word}"),
    }
}

fn main() -> Result<(), String> {
    print!("before, ");
    for word in std::env::args() {
        println!("a word of {}", word.len() > 0);
    }
    let mut args = std::env::args();
    args.next();
    let Some(word) = args.next() else {
        return Ok(());
    };
    let number = fail(&word).unwrap();
    println!("{number}");
    Ok(())
}
