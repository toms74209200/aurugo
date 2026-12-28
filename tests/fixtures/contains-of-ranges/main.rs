mod sample;

fn main() {
    for value in [
        i32::MIN,
        -4,
        -3,
        -1,
        0,
        1,
        2,
        5,
        8,
        9,
        10,
        i32::MAX - 1,
        i32::MAX,
    ] {
        for byte in [0, b'`', b'a', b'z', b'{', 254, 255] {
            sample::integers(value, byte, u64::MAX - u64::from(byte / 127));
        }
    }
    let characters = [
        '\u{0}',
        '`',
        'a',
        'z',
        '{',
        '\u{d7ff}',
        '\u{e000}',
        '\u{e001}',
        char::MAX,
    ];
    let floats = [
        f64::NAN,
        f64::NEG_INFINITY,
        f64::MIN,
        -0.5,
        -0.0,
        0.0,
        5e-324,
        0.5,
        9007199254740992.0,
        f64::MAX,
        f64::INFINITY,
    ];
    for start in 0..11 {
        for end in 0..11 {
            sample::without_a_start_of_floats(floats[start], floats[end]);
            for value in 0..11 {
                sample::floats(floats[value], floats[start], floats[end]);
                if start < 9 && end < 9 && value < 9 {
                    sample::characters(characters[value], characters[start], characters[end]);
                }
            }
        }
    }
    for value in [
        f32::NAN,
        f32::NEG_INFINITY,
        f32::MIN,
        -0.0,
        0.0,
        1e-45,
        0.1,
        0.3,
        f32::MAX,
        f32::INFINITY,
    ] {
        sample::singles(value);
    }
    for value in 0..9 {
        let byte = [0, 96, 97, 255][value % 4];
        sample::without_an_end(value as i32, byte, characters[value], floats[value]);
        sample::without_a_start(value as i32, byte, characters[value]);
        println!("{}", sample::filled(&[7, 8, 9], value));
    }
    for at in 0..5 {
        let mut span = sample::Span {
            start: at,
            end: at + 1,
            bytes: vec![0; at],
        };
        println!("{} {}", span.holds(&at), span.holds(&(at + 1)));
        println!("{} {}", span.holds_after_a_move(), span.fits_after_a_move());
        println!("{} {} {}", span.start, span.end, span.bytes.len());
    }
    for value in [0, 1, 4, 5, 6, 9, 10] {
        sample::in_order(value, false);
        sample::in_order(value, true);
        sample::changed(value);
        sample::closures(&[-1, 0, 1, 2, 3, 4, 5, 6], value);
    }
    for value in [
        None,
        Some(1),
        Some(5),
        Some(10),
        Some(19),
        Some(28),
        Some(29),
    ] {
        for end in [None, Some(0), Some(6), Some(20)] {
            println!("{:?}", sample::first_within(value, end));
        }
    }
}
