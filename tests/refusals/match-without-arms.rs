enum Never {}

fn f(never: Never) -> u8 {
    match never {}
}
