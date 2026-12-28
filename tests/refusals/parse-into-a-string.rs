pub fn name(text: &str) -> Result<String, String> {
    text.parse::<String>().map_err(|e| e.to_string())
}
