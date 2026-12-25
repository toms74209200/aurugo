fn leaked(a: u8) -> &'static u8 {
    Box::leak(Box::new(a))
}
