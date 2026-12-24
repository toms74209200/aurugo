fn traced(a: u8) -> u8 {
    println!("called with {a}");
    a
}

fn of_option(a: Option<u8>) {
    println!("{}", a.is_some_and(|value| traced(value) == 0));
    println!("{}", a.map(|value| traced(value) / 2).unwrap_or(9));
    println!(
        "{}",
        a.and_then(|value| Some(traced(value) / 3)).unwrap_or(9)
    );
    println!("{}", a.filter(|value| traced(*value) > 5).unwrap_or(9));
    println!("{}", a.or_else(|| Some(traced(1))).unwrap_or(9));
    println!("{}", a.unwrap_or_else(|| traced(2)));
    println!("{}", a.ok_or_else(|| traced(3)).err().unwrap_or(9));
    println!("{}", a.ok_or_else(|| traced(3)).unwrap_or(8));
}

fn of_result(a: Result<u8, u8>) -> Result<u8, u8> {
    println!("{}", a.is_ok_and(|value| traced(value) == 0));
    let halved = a.map(|value| traced(value) / 2);
    println!("{} {}", halved.unwrap_or(9), halved.err().unwrap_or(9));
    let read = a.map_err(|error| traced(error) + 1);
    println!("{} {}", read.unwrap_or(9), read.err().unwrap_or(9));
    let next = a.and_then(|value| {
        if traced(value) > 5 {
            Ok(value - 5)
        } else {
            Err(7)
        }
    });
    println!("{} {}", next.unwrap_or(9), next.err().unwrap_or(9));
    let other = a.or_else(|error| {
        if traced(error) > 5 {
            Err(error - 5)
        } else {
            Ok(7)
        }
    });
    println!("{} {}", other.unwrap_or(9), other.err().unwrap_or(9));
    println!("{}", a.unwrap_or_else(|error| traced(error) + 2));
    a
}

pub fn run() {
    of_option(None);
    of_option(Some(0));
    of_option(Some(8));
    for a in vec![0, 8] {
        println!("{}", of_result(Ok(a)).is_ok());
        println!("{}", of_result(Err(a)).is_ok());
    }
}
