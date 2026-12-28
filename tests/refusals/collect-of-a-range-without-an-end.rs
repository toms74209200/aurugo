fn f(a: u8) -> Vec<u8> {
    (a..).map(|b| b / 2)
        .collect()
}
