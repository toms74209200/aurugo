trait Area {
    fn area(&self) -> u32;

    fn turned(&self) -> u32 {
        self.area().rotate_left(1)
    }
}
