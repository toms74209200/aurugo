fn f(a: (u8, u8)) -> bool {
    matches!(
        a,
        (b, 1)
        | (1, b) if b > 1
    )
}
