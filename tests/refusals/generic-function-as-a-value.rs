fn itself<T>(value: T) -> T {
    value
}

fn number() -> u8 {
    let function = itself::<u8>;
    function(1)
}
