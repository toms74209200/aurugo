fn made() -> Vec<u8> {
    vec![1]
}

fn last(a: u8) -> Option<u8> {
    made().pop()
}
