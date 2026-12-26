mod start {
    pub mod main {
        pub fn main() -> &'static str {
            "a main of its own"
        }
    }

    pub fn init() {
        println!("init only when called");
    }

    pub fn run() {
        let main = main::main();
        println!("{main}");
        let count = std::env::args().map(|_| 1).sum::<i32>();
        if count > 1 {
            twice(crate::main_of_two);
        }
    }

    fn twice(run: impl Fn()) {
        run();
        run();
        init();
    }
}

struct Program {}

impl Program {
    fn main(&self) {
        println!("a method");
    }
}

fn main_of_two() {
    Program {}.main();
    if !std::env::args().map(|word| word == "again").collect::<Vec<bool>>()[1] {
        return;
    }
    println!("again");
}

use start::run as main;
