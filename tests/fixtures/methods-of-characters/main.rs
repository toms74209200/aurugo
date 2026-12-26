mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

const OF_BOTH: [&str; 11] = [
    "ascii",
    "ascii alphabetic",
    "ascii uppercase",
    "ascii lowercase",
    "ascii alphanumeric",
    "ascii digit",
    "ascii hexdigit",
    "ascii punctuation",
    "ascii graphic",
    "ascii whitespace",
    "ascii control",
];
const OF_CHARACTERS: [&str; 9] = [
    "alphabetic",
    "numeric",
    "alphanumeric",
    "whitespace",
    "uppercase",
    "lowercase",
    "control",
    "k in any case",
    "digit",
];

fn show_ranges(class: &str, codes: impl Iterator<Item = u32>, holds: impl Fn(u32) -> bool) {
    let mut before = false;
    for code in codes {
        let now = holds(code);
        if now != before {
            println!("{class} from {code}: {now}");
        }
        before = now;
    }
}

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(message) => println!("{what} panics: {}", message.downcast_ref::<&str>().unwrap()),
    }
}

fn main() {
    set_hook(Box::new(|_| {}));
    let every = || (0..=0x10ffff).filter_map(char::from_u32);
    for class in OF_BOTH.iter().chain(&OF_CHARACTERS) {
        let codes = every().map(u32::from);
        show_ranges(class, codes, |code| {
            sample::holds(class, char::from_u32(code).unwrap())
        });
    }
    for class in OF_BOTH.iter().chain(&["k in any case"]) {
        show_ranges(class, 0..=255, |code| {
            sample::holds_for_byte(class, code as u8)
        });
    }
    let mut lengths = (0, 0);
    for c in every() {
        let code = u32::from(c);
        let (upper, lower) = sample::changed(c);
        if (upper, lower) != (c, c) {
            println!("{code} {} {}", u32::from(upper), u32::from(lower));
        }
        if sample::lengths(c) != lengths {
            lengths = sample::lengths(c);
            println!("{code} takes {} {}", lengths.0, lengths.1);
        }
        if sample::digit(c, 36) != 99 {
            println!("{code} is {}", sample::digit(c, 36));
        }
    }
    for b in 0..=255 {
        let (upper, lower) = sample::changed_byte(b);
        println!("{b} {upper} {lower} {}", u32::from(sample::from_byte(b)));
    }
    for number in [
        0, 0xd7ff, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xe000, 0x10ffff, 0x110000,
    ]
    .into_iter()
    .chain([0x7fffffff, 0x80000000, 0x80000041, u32::MAX])
    {
        println!("{number} {}", sample::number_again(number));
    }
    for radix in [0, 1, 2, 3, 8, 10, 11, 16, 35, 36, 37, u32::MAX] {
        for c in [
            '0', '1', '2', '7', '9', 'a', 'A', 'f', 'z', 'Z', '/', ':', '@', '[', '`', '{', 'é',
        ] {
            attempt("digit", || sample::digit(c, radix));
            attempt("is_digit", || sample::is_digit(c, radix));
        }
        for number in [0, 1, 9, 10, 35, 36, 37, u32::MAX] {
            attempt("from_digit", || {
                u32::from(sample::from_digit(number, radix))
            });
        }
    }
    let ends = [
        '\0',
        'a',
        'b',
        '\u{d7ff}',
        '\u{e000}',
        '\u{e001}',
        '\u{10fffe}',
        char::MAX,
    ];
    for first in ends {
        for last in ends {
            let (included, sum, excluded, without_last) = sample::count(first, last);
            println!("{included} {sum} {excluded} {without_last}");
        }
    }
    sample::loops();
    sample::places();
    sample::functions();
}
