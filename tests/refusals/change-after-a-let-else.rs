enum Shape {
    Empty,
    Square(u32),
}

impl Shape {
    fn grow(&mut self) {
        let Shape::Square(side) = self else { return };
        *side += 1;
    }
}
