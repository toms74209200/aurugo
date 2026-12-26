struct Word {
    first: char,
    rest: Vec<u8>,
}

pub fn holds(class: &str, c: char) -> bool {
    match class {
        "alphabetic" => c.is_alphabetic(),
        "numeric" => c.is_numeric(),
        "alphanumeric" => c.is_alphanumeric(),
        "whitespace" => c.is_whitespace(),
        "uppercase" => c.is_uppercase(),
        "lowercase" => c.is_lowercase(),
        "control" => c.is_control(),
        "ascii" => c.is_ascii(),
        "ascii alphabetic" => c.is_ascii_alphabetic(),
        "ascii uppercase" => c.is_ascii_uppercase(),
        "ascii lowercase" => c.is_ascii_lowercase(),
        "ascii alphanumeric" => c.is_ascii_alphanumeric(),
        "ascii digit" => c.is_ascii_digit(),
        "ascii hexdigit" => c.is_ascii_hexdigit(),
        "ascii punctuation" => c.is_ascii_punctuation(),
        "ascii graphic" => c.is_ascii_graphic(),
        "ascii whitespace" => c.is_ascii_whitespace(),
        "ascii control" => c.is_ascii_control(),
        "k in any case" => c.eq_ignore_ascii_case(&'k'),
        _ => c.is_digit(36),
    }
}

pub fn holds_for_byte(class: &str, b: u8) -> bool {
    match class {
        "ascii" => b.is_ascii(),
        "ascii alphabetic" => b.is_ascii_alphabetic(),
        "ascii uppercase" => b.is_ascii_uppercase(),
        "ascii lowercase" => b.is_ascii_lowercase(),
        "ascii alphanumeric" => b.is_ascii_alphanumeric(),
        "ascii digit" => b.is_ascii_digit(),
        "ascii hexdigit" => b.is_ascii_hexdigit(),
        "ascii punctuation" => b.is_ascii_punctuation(),
        "ascii graphic" => b.is_ascii_graphic(),
        "ascii whitespace" => b.is_ascii_whitespace(),
        "ascii control" => b.is_ascii_control(),
        _ => b.eq_ignore_ascii_case(&b'K'),
    }
}

pub fn changed(c: char) -> (char, char) {
    (c.to_ascii_uppercase(), c.to_ascii_lowercase())
}

pub fn changed_byte(b: u8) -> (u8, u8) {
    (u8::to_ascii_uppercase(&b), b.to_ascii_lowercase())
}

pub fn lengths(c: char) -> (usize, usize) {
    (c.len_utf8(), c.len_utf16())
}

pub fn digit(c: char, radix: u32) -> u32 {
    c.to_digit(radix).unwrap_or(99)
}

pub fn is_digit(c: char, radix: u32) -> bool {
    c.is_digit(radix)
}

pub fn from_digit(number: u32, radix: u32) -> char {
    char::from_digit(number, radix).unwrap_or('-')
}

pub fn number_again(number: u32) -> u32 {
    match char::from_u32(number) {
        Some(c) => u32::from(c),
        None => 0,
    }
}

pub fn from_byte(b: u8) -> char {
    char::from(b)
}

pub fn count(first: char, last: char) -> (u32, u64, u32, u64) {
    let (mut included, mut excluded) = (0, 0);
    let (mut sum, mut sum_without_last) = (0, 0);
    for c in first..=last {
        included += 1;
        sum += u64::from(c);
    }
    for c in first..last {
        excluded += 1;
        sum_without_last += u64::from(c);
    }
    (included, sum, excluded, sum_without_last)
}

pub fn loops() {
    for c in 'a'..='e' {
        print!("{c}");
    }
    for c in 'a'..'e' {
        print!("{c}");
    }
    for _ in 'x'..='z' {
        print!(".");
    }
    println!();
    for c in '\u{d7fe}'..='\u{e001}' {
        print!("{} ", u32::from(c));
    }
    for c in '\u{d7fe}'..'\u{e000}' {
        print!("{} ", u32::from(c));
    }
    for c in '\u{10fffe}'..=char::MAX {
        print!("{} ", u32::from(c));
    }
    println!();
    'outer: for mut c in '\u{d7fd}'..='\u{e002}' {
        if c == '\u{d7fe}' {
            continue;
        }
        for d in 'a'..='c' {
            match d {
                'b' if c == '\u{d7ff}' => continue 'outer,
                'c' if c == '\u{e001}' => break 'outer,
                _ => print!("{d}"),
            }
        }
        print!("{}", u32::from(c));
        c = 'z';
        c.make_ascii_uppercase();
        println!("{c}");
    }
    let last = &'c';
    for c in 'a'..=*last {
        let shown = match c {
            'b' => continue,
            c => c.to_ascii_uppercase(),
        };
        print!("{shown}");
    }
    println!();
}

fn next(index: &mut usize) -> usize {
    *index += 1;
    *index - 1
}

pub fn places() {
    let mut word = Word {
        first: 'ß',
        rest: vec![b'a', b'z', b'{', b'A'],
    };
    word.first.make_ascii_uppercase();
    print!("{} ", word.first);
    word.first = 'q';
    let first = &mut word.first;
    first.make_ascii_uppercase();
    print!("{} ", word.first);
    let mut index = 0;
    word.rest[next(&mut index)].make_ascii_uppercase();
    word.rest[next(&mut index)].make_ascii_uppercase();
    word.rest[next(&mut index)].make_ascii_uppercase();
    word.rest[next(&mut index)].make_ascii_lowercase();
    println!("{:?} {index}", word.rest);
}

pub fn functions() {
    let letters = vec!['a', 'É', '7', ' ', '٣'];
    let of_letters: Vec<char> = letters
        .iter()
        .copied()
        .filter(|c| c.is_alphabetic())
        .collect();
    let upper: Vec<char> = letters.iter().map(char::to_ascii_uppercase).collect();
    let numeric: Vec<bool> = letters.iter().map(|c| c.is_numeric()).collect();
    println!("{of_letters:?} {upper:?} {numeric:?}");
    println!("{:?}", Some('b').map(char::is_lowercase));
    println!("{:?}", Some('b').filter(char::is_ascii_digit));
    println!("{:?}", Some(0x1f600).and_then(char::from_u32));
    println!("{:?}", Some(0xd800).and_then(char::from_u32));
    println!("{:?}", Some(b'~').map(char::from));
    let boxed = Box::new('x');
    println!("{} {}", boxed.is_alphabetic(), boxed.to_ascii_uppercase());
    println!("{:?} {:?}", char::MIN, char::REPLACEMENT_CHARACTER);
}
