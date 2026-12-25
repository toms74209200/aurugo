trait Area {
    fn area(&self) -> u8;
}

fn area(of: &dyn Area) -> u8 {
    of.area::<u8>()
}
