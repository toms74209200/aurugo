use std::env;

mod words;

struct Options {
    word: String,
    times: usize,
}

fn read(mut args: Vec<String>) -> Option<Options> {
    let word = args.pop()?;
    let times = args.len();
    Some(Options { word, times })
}

fn main() {
    let all: Vec<String> = env::args().collect();
    println!("{} arguments", all.len() - 1);
    let mut rest = env::args();
    rest.next();
    while let Some(word) = rest.next() {
        println!("[{word}] {}", words::is_long(&word));
    }
    let mut position = 0;
    for argument in std::env::args() {
        if position > 0 {
            println!("{position}: {argument:?}");
        }
        position += 1;
    }
    let lengths = env::args().map(|word| word.len());
    let short = lengths.filter(|length| *length < 4).collect::<Vec<usize>>();
    println!("{short:?}");
    for (position, word) in env::args().enumerate().skip(1) {
        println!("{position} {word}");
    }
    env::args();
    if all.len() == 1 {
        return;
    }
    if let Some(Options { word, times }) = read(all) {
        println!("{word} after {times}");
    }
}
