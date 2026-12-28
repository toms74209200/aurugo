pub fn color(text: &str) -> Option<u32> {
    u32::from_str_radix(text, 16).ok()
}
