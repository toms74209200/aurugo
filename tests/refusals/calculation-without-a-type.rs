fn next(turns: u8) -> u8 {
    let mut before = None;
    for _ in 0..turns {
        match before {
            Some(last) => {
                let next = last - 1;
            }
            None => {}
        }
        before = None;
    }
    turns
}
