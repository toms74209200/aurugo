fn depth<T>(levels: u8, value: T) -> u8 {
    if levels == 0 {
        0
    } else {
        depth(levels - 1, Some(value))
    }
}
