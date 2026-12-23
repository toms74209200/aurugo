pub fn first() -> u8 {
    let range = std::ops::Range {
        start: 1u8,
        ..Default::default()
    };
    range.start
}
