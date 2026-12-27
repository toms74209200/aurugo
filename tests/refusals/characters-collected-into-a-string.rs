fn letters(a: &str) -> String {
    a.chars()
        .filter(|b| b.is_alphabetic())
        .collect()
}
