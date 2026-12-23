pub fn from_each_kind(borrowed: &str, reference: &String, owned: String) -> Vec<String> {
    vec![
        String::new(),
        String::from("literal"),
        String::from(borrowed),
        String::from(reference),
        String::from(owned),
        String::from(if reference.is_empty() { "none" } else { borrowed }),
    ]
}
