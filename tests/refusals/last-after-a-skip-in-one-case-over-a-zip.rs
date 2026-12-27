fn even(byte: u8) -> Option<u8> {
    println!("even {byte}");
    if byte % 2 == 0 { Some(byte) } else { None }
}

fn parts(pair: (u8, char)) -> Vec<u8> {
    vec![pair.0, 1]
}

fn last(bytes: &[u8], text: &str, start: Option<usize>) -> Option<u8> {
    let pairs = match start {
        None => {
            let changed = bytes.iter().copied().filter_map(even);
            changed.zip(text.chars()).flat_map(parts).skip(0)
        }
        Some(count) => {
            let changed = bytes.iter().copied().filter_map(even);
            changed.zip(text.chars()).flat_map(parts).skip(count)
        }
    };
    pairs.last()
}
