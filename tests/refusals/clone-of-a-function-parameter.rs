fn twice<F: Fn(u8) -> u8 + Clone>(change: F) -> u8 {
    let again = change.clone();
    again(change(1))
}
