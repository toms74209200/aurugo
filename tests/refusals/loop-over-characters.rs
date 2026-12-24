fn letters() -> String {
    let mut letters = String::new();
    for letter in 'a'..='z' {
        letters.push(letter);
    }
    letters
}
