fn checked(a: Option<u8>) -> bool {
    matches!(a, Some(1 | 2))
}
