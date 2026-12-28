use std::num::ParseIntError;

fn main() -> Result<(), ParseIntError> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut total = 0;
    for word in words.iter() {
        let number: i8 = word.trim().parse()?;
        println!("{number}");
        total += number as i32;
    }
    let is_small = words[0].parse::<bool>().unwrap_or(total < 100);
    println!("{total} {is_small}");
    let digit: u8 = words[0].parse().expect("no digit first");
    println!("{digit}");
    Ok(())
}
