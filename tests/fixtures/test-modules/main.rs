#[path = "sample.rs"]
mod sample;

fn main() {
    println!("{} {}", sample::half(9), sample::sixth(40));
}
