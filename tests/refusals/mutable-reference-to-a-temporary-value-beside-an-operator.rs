fn text() -> String {
    "a".to_string()
}
fn joined(a: String) -> String {
    a + &mut text()
}
