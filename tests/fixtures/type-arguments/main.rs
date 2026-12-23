mod sample;

fn main() {
    println!("{} {}", sample::wrapping(101), sample::wrapping(1));
    println!("{}", sample::lengths());
    println!("{}", sample::second(2));
    println!("{}", sample::count_missing());
    for value in [9, 10] {
        match sample::parsed(value) {
            Ok(value) => println!("{value}"),
            Err(error) => println!("{error}"),
        }
    }
    println!("{}", sample::leaves());
}
