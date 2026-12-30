fn joined(a: String, b: &mut String) -> String {
    let join = |all, more| {
        all + more
    };
    join(a, b)
}
