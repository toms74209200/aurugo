mod sample;

fn main() {
    println!("{} {}", sample::pushed(3).len(), sample::pushed(3)[0]);
    println!("{}", sample::found("a").unwrap_or(-1));
    println!("{}", sample::found("b").unwrap_or(-1));
    println!("{}", sample::arguments(5));
    println!("{}", sample::references(4));
    println!("{}", sample::closures(20));
}
