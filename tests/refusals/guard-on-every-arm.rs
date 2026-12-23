fn sign(a: i8) -> i8 {
    match a {
        b if b < 0 => -1,
        b if b >= 0 => 1,
    }
}
