fn first(a: &mut Vec<u8>) -> &mut u8 {
    &mut a[0]
}

fn f(a: &mut Vec<u8>) {
    let mut b = Vec::new();
    *first(a) += b[0];
    b.push(&1);
}
