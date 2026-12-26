fn main() {
    let classes: [(&str, fn(char) -> bool); 5] = [
        ("ALPHABETIC", char::is_alphabetic),
        ("LOWERCASE", char::is_lowercase),
        ("NUMERIC", char::is_numeric),
        ("UPPERCASE", char::is_uppercase),
        ("WHITESPACE", char::is_whitespace),
    ];
    for (name, holds) in classes {
        let holds = |code| char::from_u32(code).is_some_and(holds);
        let codes = 0..=u32::from(char::MAX);
        let ends = codes.filter(|&code| holds(code) != code.checked_sub(1).is_some_and(holds));
        let ends: Vec<String> = ends.map(|code| format!("0x{code:x}")).collect();
        println!("\npub(super) const {name}: [u32; {}] =", ends.len());
        println!("[{}];", ends.join(", "));
    }
}
