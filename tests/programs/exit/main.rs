use std::process::exit;

struct Counter {
    left: i32,
}

impl Counter {
    fn step(&mut self) -> i32 {
        if self.left == 0 {
            println!("no steps left");
            exit(3)
        }
        self.left -= 1;
        self.left
    }
}

fn status(word: &str) -> i32 {
    match word {
        "zero" => 0,
        "large" => 256 + 5,
        "negative" => -1,
        "nested" => {
            let mut counter = Counter { left: 2 };
            loop {
                let left = counter.step();
                println!("{left} left");
            }
        }
        "closure" => None.unwrap_or_else(|| {
            println!("in a closure");
            exit(4)
        }),
        "borrowed" => leave(&9),
        _ => return 1,
    }
}

fn leave(status: &i32) -> i32 {
    eprint!("leaving, ");
    std::process::exit(*status)
}

fn main() {
    print!("no line, ");
    eprint!("an error, ");
    let mut args = std::env::args();
    args.next();
    let status = status(&args.next().unwrap_or("none".to_string()));
    println!("status {status}");
    if status != 1 {
        exit(status);
    }
    println!("the end");
}
