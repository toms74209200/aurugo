mod sample;

fn main() {
    let bytes = [0, 1, 3, 4, 127, 128, 252, 254, 255];
    let signed = [-128, -127, -2, 0, 3, 126, 127];
    for a in bytes {
        for b in bytes {
            sample::small(a, b);
        }
    }
    for a in signed {
        for b in signed {
            sample::signed(a, b);
        }
    }
    for a in [3, u64::MAX - 2, u64::MAX] {
        for b in [i64::MIN, i64::MIN + 1, 0, i64::MAX - 1, i64::MAX] {
            sample::large(a, b, &[7, 8, 9]);
        }
    }
    let characters = [
        '\u{0}',
        'a',
        'd',
        '\u{d7ff}',
        '\u{e000}',
        '\u{e002}',
        '\u{10fffe}',
        char::MAX,
    ];
    for a in characters {
        for b in characters {
            sample::characters(a, b);
        }
    }
    for order in 0..256 {
        let order: Vec<bool> = (0..8).map(|bit| order >> bit & 1 == 0).collect();
        for (a, b) in [(0, 5), (250, 255), (0, 0), (255, 255), (2, 1)] {
            sample::both_ends(a, b, &order);
        }
    }
    let values = [1, 2, 3, 4, 5];
    for length in 0..=5 {
        for (a, b) in [(0, 0), (0, 3), (-2, 3), (2, 9), (3, 1)] {
            sample::zips(&values[..length], a, b);
        }
        sample::literals(length as u64, length % 2 == 0);
        println!("{:?}", sample::uses(&values[..length], length));
        sample::bounds(&mut vec![7; length], length as u8);
    }
}
