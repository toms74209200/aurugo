fn f(a: &mut Vec<u8>) {
    a.push(1);
    a.drain(..1);
}
