#[path = "sample.rs"]
mod sample;

fn main() {
    println!("steps_of {}", sample::steps_of(4));
    println!("is_same {} {}", sample::is_same(12, 2), sample::is_same(12, 3));
    println!("grown {}", sample::grown(3, 4));
    println!("larger {}", sample::larger(3, 4));
    let counts = sample::counts(&["a", "bcd"]);
    println!("counts {} {} {}", counts.len(), counts["a"], counts["bcd"]);
    println!("lists {}", sample::lists(6));
}
