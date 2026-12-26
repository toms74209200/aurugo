fn first(a: &mut Vec<u8>, b: &mut Vec<u8>, is_part: bool) {
    let c = match is_part {
        true => &mut a[1..],
        false => b,
    };
    c[0] = 1;
}
