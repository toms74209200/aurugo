fn f<'a>(mut a: &'a mut Vec<u8>, b: &'a mut Vec<u8>) {
    a[{
        a = b;
        0
    }] = 1;
}
