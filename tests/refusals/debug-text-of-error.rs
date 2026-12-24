#[derive(Debug)]
struct Failed {
    code: u8,
}

fn f(a: Result<u8, Failed>, b: Result<u8, Failed>) -> u8 {
    let c = a.unwrap_or(1);
    c + b
        .unwrap()
}
