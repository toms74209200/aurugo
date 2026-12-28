pub fn letter(text: &str) -> char {
    let trimmed = text.trim();
    trimmed.parse().unwrap()
}
