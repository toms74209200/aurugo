fn first(a: &mut Vec<u8>) -> usize {
    vec![a.iter_mut().next()].len()
}
