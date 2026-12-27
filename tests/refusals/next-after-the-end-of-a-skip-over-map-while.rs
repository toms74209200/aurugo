fn asked(a: &[u8]) -> Option<u8> {
    let mut b = a.iter().map_while(|c| if *c > 1 { Some(*c) } else { None }).skip(1);
    b.next();
    b.next()
}
