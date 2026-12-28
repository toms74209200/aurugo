fn f(a: &str) -> bool {
    let b = |c| a.get(c).is_some();
    b(1..2)
}
