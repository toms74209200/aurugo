fn next(a: u8) -> u8 {
    a + 1
}

fn applied(a: u8) -> u8 {
    let function = next as fn(u8) -> u8;
    function(a)
}
