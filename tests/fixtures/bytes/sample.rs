use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(u32),
    Word(Vec<u8>),
    Other(u8),
}

fn same<T: Copy>(value: T) -> T {
    value
}

pub fn class(b: u8) -> u8 {
    match b {
        b'a'..=b'z' | b'_' => 1,
        b'0'..=b'9' => 2,
        b'\n' | b'\'' | b'\\' | b'"' | 9 => 3,
        10 | b'\t' | b' ' => 4,
        0x80..=b'\xfe' => 5,
        b'\xff' => 6,
        ..b'\x08' => 7,
        _ => 8,
    }
}

pub fn chosen(b: u8, is_open: bool) -> u8 {
    match b {
        b'a' | 98 if is_open => 1,
        98 | b'c' => 2,
        b'd' => 3,
        _ => 4,
    }
}

pub fn tokens(source: &[u8]) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < source.len() {
        let token = match source[at] {
            b'0'..=b'9' => {
                let mut number = 0;
                while at < source.len() && source[at].is_ascii_digit() {
                    number = number * 10 + (source[at] - b'0') as u32;
                    at += 1;
                }
                Token::Number(number)
            }
            b if b.is_ascii_alphabetic() || b == b'_' => {
                let mut word = Vec::new();
                while at < source.len() && matches!(source[at], b'_' | b'a'..=b'z' | b'A'..=b'Z') {
                    word.push(source[at].to_ascii_lowercase());
                    at += 1;
                }
                Token::Word(word)
            }
            b' ' | b'\t' => {
                at += 1;
                continue;
            }
            other => {
                at += 1;
                Token::Other(other)
            }
        };
        tokens.push(token);
    }
    tokens
}

pub fn values() {
    let a = b'a';
    let mut sum = 0;
    for b in b'a'..=b'c' {
        sum += b as u32;
    }
    for b in b'\0'..b'\x05' {
        sum += b as u32;
    }
    for b in b'\xfe'..=b'\xff' {
        sum += b as u32;
    }
    println!("{sum}");
    let bytes = vec![b'a', b'\x7f', b'\xff'];
    let mut counts = HashMap::new();
    counts.insert(b'a', b'b' + 1);
    println!("{bytes:?} {:?} {}", counts.get(&b'a'), same(b'b'));
    println!("{} {a} {:?} {:3}|", b'a', b'\'', b'\r');
    println!("{} {}", b'a' as char, b'\xe9' as char);
    println!("{} {} {}", b'\xff' as i8, b'a' as u32, b'a' as f64 + 0.5);
    println!("{} {} {}", b'a' / 2, a / b'\x02', b'a' % b'\x07');
    println!("{} {} {}", a + b'\x01', b'\x64' - b'\x01', b'\x02' * a);
    println!("{} {}", b'\x01' << 3, a >> b'\x01');
    println!("{} {} {}", !b'a', b'a' ^ b' ', a | b'\x80');
    println!("{} {}", b'\x02'.pow(5), b'b'.min(b'a'));
    println!("{} {}", b'a'.count_ones(), b'a'.abs_diff(b'c'));
    println!("{} {}", Some(b'a') == Some(97), b'a' < b'b');
    println!("{} {}", vec![1, 2, 3][b'\x01' as usize], (b'a', 'a').0);
    println!("{}", (b'a', a) < (a, b'b'));
    let chosen = if a == b'a' { b'x' } else { b'y' };
    println!("{chosen} {}", matches!(b'q', b'p'..=b'r'));
}
