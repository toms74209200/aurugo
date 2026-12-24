fn last(mut a: Vec<u8>) -> Vec<u8> {
    let add = || {
        a.push(1);
        a
    };
    a = vec![2];
    add()
}
