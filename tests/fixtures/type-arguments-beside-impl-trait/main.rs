mod sample;

use sample::Tag;

fn main() {
    for sum in sample::sums() {
        println!("{sum}");
    }
    let (length, other) = sample::on_a_shelf();
    println!("{length} {other}");
    let (number, text) = sample::by_name();
    println!("{number} {text}");
    let (value, label) = sample::labelled::<i8>(-5, Tag { text: "label" });
    println!("{value} {label}");
}
