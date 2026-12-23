fn f(a: u8) -> u8 {
    'found: {
        if a == 1 {
            break 'found 2;
        }
        3
    }
}
