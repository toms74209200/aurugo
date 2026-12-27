fn size(a: f32, is_first: bool) -> u8 {
    match a {
        -7e-46f32 if is_first => 0,
        0.0 => 1,
        _ => 2,
    }
}
