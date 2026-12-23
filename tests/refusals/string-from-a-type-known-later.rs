fn copied(text: String) -> Option<String> {
    let mut last = None;
    let copy = match last {
        Some(before) => {
            String::from(before)
        }
        None => String::new(),
    };
    last = Some(text);
    last
}
