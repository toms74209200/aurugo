macro_rules! print_twice {
    ($text:expr) => { println!("{}", $text); println!("{}", $text) };
}
