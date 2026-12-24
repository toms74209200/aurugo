trait Area {
    fn area(&self) -> u32;
}

enum Shape<T> {
    Empty,
    Square(T),
}

impl Area for Shape<u32> {
    fn area(&self) -> u32 {
        1
    }
}

fn boxed() -> Box<dyn Area> {
    Box::new(Shape::Square(1))
}
