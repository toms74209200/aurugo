trait Shape {
    fn clone(&self) -> u8;
}

fn copied(shape: &dyn Shape) -> u8 {
    shape.clone()
}
