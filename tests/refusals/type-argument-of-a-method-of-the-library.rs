fn large(value: Option<u8>) -> bool {
    match value.ok_or::<u64>(1) {
        Ok(_) => false,
        Err(error) => error - 2 > 5,
    }
}
