mod sample;

fn main() {
    let words = ["a".to_string(), "bcd".to_string()];
    for length in sample::lengths("a bcd", &words) {
        println!("{length}");
    }
    for length in sample::lengths("", &[]) {
        println!("{length}");
    }
}
