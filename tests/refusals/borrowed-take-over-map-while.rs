fn asked(a: &[u8]) -> Vec<u8> {
    let mut b = a.iter().map_while(|c| if *c > 1 { Some(*c) } else { None }).take(4);
    b.by_ref()
        .filter(|c| *c > 2)
        .collect()
}
