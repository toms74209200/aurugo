fn f(a: String) -> usize {
    match a {
        ref b => b.len(),
    }
}
