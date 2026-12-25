fn grow(a: Box<&mut u8>) {
    **a += 1;
}
