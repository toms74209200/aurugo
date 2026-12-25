fn main() {
    let is_escaped = |code: u32| match char::from_u32(code) {
        Some('"' | '\'' | '\\') => false,
        Some(character) => character.escape_debug().count() > 1,
        None => true,
    };
    let codes = 0..=u32::from(char::MAX);
    let ends = codes.filter(|&code| {
        let before = code.checked_sub(1).is_some_and(is_escaped);
        is_escaped(code) != before
    });
    let ends: Vec<String> = ends.map(|code| format!("0x{code:x},")).collect();
    println!("\npub(super) const ESCAPED: &str = \" = []rune{{");
    for line in ends.chunks(16) {
        println!("\t{}", line.join(" "));
    }
    println!("}}\";");
}
