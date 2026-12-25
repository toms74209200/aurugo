trait Area<'a> {
    fn area(&self) -> &'a u8;
}

fn area<'a, T: Area<'a>>(of: &T) -> u8 {
    let first = Area::<'a>::area(of);
    let second = <T as Area<'a, u8>>::area(of);
    first + second
}
