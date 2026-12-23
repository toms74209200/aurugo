enum Shape {
    Empty,
    Square(u32),
}

impl Shape {
    fn grow(&mut self) {
        match self {
            Shape::Empty => {}
            Shape::Square(side) => *side += 1,
        }
    }
}
