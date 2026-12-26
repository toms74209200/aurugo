mod sample;

use sample::Wrapper;

fn main() {
    println!("constants {} {} {}", sample::MAX_SIZE, sample::NAME, sample::Point::LARGEST);
    println!("numbers {}", sample::numbers());
    println!("values {}", sample::values());
    println!("casts {}", sample::casts());
    println!("floats {}", sample::floats());
    println!("extremes {}", sample::extremes());
    println!("bytes {}", sample::bytes());
    for index in 0..5 {
        let mode = sample::mode_of(index);
        println!("mode {} {}", sample::mode_number(mode), sample::of_mode(mode));
    }
    for number in [-42, -43, -50, i32::MIN, -1, 0, 6, 7, 43, 42, 41] {
        println!("of_number {}", sample::of_number(number));
    }
    for text in ["aurugo", "", "Aurugo"] {
        println!("of_text {}", sample::of_text(text));
    }
    for letter in ['a', 'w', 'x', 'y', 'z', char::MAX, 'A'] {
        println!("of_letter {}", sample::of_letter(letter));
    }
    for number in [0.0, -0.0, std::f64::consts::PI, 0.05, 0.1, 3.0, f64::NAN] {
        println!("of_float {}", sample::of_float(number));
    }
    for option in [Some(42), Some(6), Some(7), Some(5), None] {
        println!("of_option {}", sample::of_option(option));
    }
    println!("changed_copies {}", sample::changed_copies());
    println!("changed_copies {}", sample::changed_copies());
    let origin = sample::borrowed_origin();
    println!("borrowed_origin {} {}", origin.x, origin.is_largest());
    println!("start {} {}", sample::start().x, sample::start().is_largest());
    println!("size {}", Wrapper { value: true }.size());
    println!("shadowed {}", sample::shadowed());
    println!("counted_to {}", sample::counted_to(3));
}
