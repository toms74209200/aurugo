fn parsed(a: &[u8]) -> Vec<u8> {
    a.iter()
        .flat_map(|b| if *b > 1 { Ok(*b) } else { Err(()) })
        .collect()
}
