trait Shape {
    fn to_owned(&self) -> u8;
}

fn copied(shape: &Box<dyn Shape>) {
    let copy = shape.to_owned();
}
