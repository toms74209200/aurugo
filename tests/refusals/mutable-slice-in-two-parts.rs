fn swap(a: &mut [u8]) {
    let (first, rest) = a.split_at_mut(1);
    std::mem::swap(&mut first[0], &mut rest[0]);
}
