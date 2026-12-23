trait Area {
    fn area(&self) -> u32;
}

enum Shape {
    Square(u32),
    Empty,
}

impl Area for Shape {
    fn area(&self) -> u32 {
        1
    }
}

fn area_of<T: Area>(shape: &T) -> u32 {
    shape.area()
}

fn area_of_square(side: u32) -> u32 {
    area_of(&Shape::Square(side))
}
