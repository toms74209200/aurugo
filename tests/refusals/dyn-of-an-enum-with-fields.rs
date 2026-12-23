trait Area {
    fn area(&self) -> u32;
}

enum Shape {
    Empty,
    Square(u32),
}

impl Area for Shape {
    fn area(&self) -> u32 {
        1
    }
}

fn boxed() -> Box<dyn Area> {
    Box::new(Shape::Empty)
}
