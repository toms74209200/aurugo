fn is_first() -> bool {
    println!("asked");
    true
}

fn size(a: i8) -> i8 {
    match a {
        1 | 2 if is_first() => 0,
        3
        | _ if is_first() => 1,
        _ => 2,
    }
}
