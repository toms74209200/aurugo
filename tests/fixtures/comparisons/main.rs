mod sample;

fn main() {
    for a in [0, 1, 254, 255] {
        for b in [0, 1, 254, 255] {
            println!("larger_of {a} {b} {}", sample::larger_of(a, b));
        }
    }
    for value in [i32::MIN, -1, 0, 5, i32::MAX] {
        println!("within {value} {}", sample::within(value, 0, 5));
    }
    for a in [false, true] {
        for b in [false, true] {
            println!("differs {a} {b} {}", sample::differs(a, b));
        }
    }
}
