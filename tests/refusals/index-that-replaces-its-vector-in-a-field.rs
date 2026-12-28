struct Holder<'a> {
    values: &'a mut Vec<u8>,
}

fn f<'a>(mut a: Holder<'a>, b: &'a mut Vec<u8>) {
    a.values[{
        a.values = b;
        0
    }] = 1;
}
