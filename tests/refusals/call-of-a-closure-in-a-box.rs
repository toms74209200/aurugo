fn doubled(a: u8) -> u8 {
    let double = Box::new(|b: u8| b * 2);
    double(a)
}
