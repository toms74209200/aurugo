fn f(a: &str) -> bool {
    a.is_empty()
        || ("a"
            .."f").contains(&a)
}
