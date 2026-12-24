fn letter(index: u8) -> String {
    let code = index + 97;
    let letter = code as char;
    letter.to_string()
}
