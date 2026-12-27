fn is_any_large(values: &[u8]) -> Option<bool> {
    values.iter().map(|value| *value > 9).max()
}
