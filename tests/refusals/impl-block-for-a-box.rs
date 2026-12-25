trait Area {
    fn area(&self) -> u8;
}

impl Area for Box<u8> {
    fn area(&self) -> u8 {
        **self
    }
}
