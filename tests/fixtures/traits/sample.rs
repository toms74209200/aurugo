pub trait Area {
    fn area(&self) -> u32;

    fn name(&self) -> &str;

    fn doubled(&self) -> u32 {
        self.area() * 2
    }

    fn is_larger(&self, than: u32) -> bool {
        self.doubled() > than * 2
    }
}

pub trait Grow {
    fn grow(&mut self, by: u32) -> u32;

    fn grow_twice(&mut self, by: u32) -> u32 {
        let first = self.grow(by);
        first + self.grow(by)
    }
}

pub trait Mark {}

trait Ended {
    fn end(self) -> u32;
}

pub struct Square {
    pub side: u32,
    pub name: String,
}

impl Square {
    pub fn new(side: u32) -> Self {
        Square {
            side,
            name: "square".to_string(),
        }
    }
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }

    fn name(&self) -> &str {
        &self.name
    }
}

impl Grow for Square {
    fn grow(&mut self, by: u32) -> u32 {
        self.side += by;
        self.side
    }
}

impl Mark for Square {}

impl Ended for Square {
    fn end(self) -> u32 {
        self.side
    }
}

#[derive(Clone, Copy)]
pub enum Size {
    Small,
    Large,
}

impl Area for Size {
    fn area(&self) -> u32 {
        match self {
            Size::Small => 1,
            Self::Large => 100,
        }
    }

    fn name(&self) -> &str {
        "size"
    }

    fn doubled(&self) -> u32 {
        self.area() + self.area() + 1
    }
}

impl Grow for Size {
    fn grow(&mut self, by: u32) -> u32 {
        if by > 1 {
            *self = Size::Large;
        }
        by
    }
}

pub enum Shape {
    Empty,
    Wide(u32, u32),
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Empty => 0,
            Shape::Wide(a, b) => *a * *b,
        }
    }

    fn name(&self) -> &str {
        match self {
            Shape::Empty => "empty",
            Shape::Wide(..) => "wide",
        }
    }
}

impl Grow for Shape {
    fn grow(&mut self, by: u32) -> u32 {
        *self = match self {
            Shape::Empty => Shape::Wide(by, 1),
            Shape::Wide(a, b) => Shape::Wide(*a + by, *b),
        };
        self.area()
    }

    fn grow_twice(&mut self, by: u32) -> u32 {
        self.grow(by * 2)
    }
}

pub fn of_square(side: u32, by: u32) -> u32 {
    let mut square = Square::new(side);
    let grown = square.grow_twice(by);
    if square.is_larger(10) {
        grown + square.doubled()
    } else {
        square.area()
    }
}

pub fn of_size(size: Size, by: u32) -> u32 {
    let mut size = size;
    let before = size.doubled();
    before + size.grow_twice(by) * 1000 + size.area()
}

pub fn of_shape(by: u32) -> u32 {
    let mut shape = Shape::Empty;
    let first = shape.grow_twice(by);
    first * 10 + shape.grow(1) + shape.doubled()
}

pub fn names(side: u32) -> Vec<String> {
    let square = Square::new(side);
    vec![
        square.name().to_string(),
        Size::Small.name().to_string(),
        Shape::Wide(1, 2).name().to_string(),
        Square::name(&square).to_string(),
    ]
}

pub fn after_end(side: u32) -> u32 {
    Square::new(side).end()
}
