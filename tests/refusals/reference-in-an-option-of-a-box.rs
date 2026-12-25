fn inside(a: &Option<Box<u8>>) -> Option<&u8> {
    a.as_deref()
}
