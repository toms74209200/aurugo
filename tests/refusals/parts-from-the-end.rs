fn name(a: &str) -> Option<&str> {
    a
        .rsplit('/')
        .next()
}
