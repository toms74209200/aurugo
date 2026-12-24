use shapes::Shape;

pub mod shapes {
    #[derive(Clone)]
    pub enum Shape {
        Empty,
        Square(u32),
        Many { sides: Vec<u32> },
    }

    pub fn drawn(kind: u32) -> Shape {
        match kind % 3 {
            0 => Shape::Empty,
            1 => Shape::Square(kind),
            _ => Shape::Many {
                sides: vec![kind, 2],
            },
        }
    }
}

trait Area {
    fn area(&self) -> u32;

    fn value(&self, by: u32, (first, second): (u32, u32)) -> u32 {
        self.area() * by + first * second
    }

    fn is_like(&self, other: &dyn Area) -> bool {
        self.area() == other.area()
    }
}

trait Grow {
    fn area(&self) -> u32;

    fn grow(&mut self, by: u32) -> u32;

    fn reset(&mut self);

    fn grow_twice(&mut self, by: u32) -> u32 {
        self.grow(by) * 10 + self.grow(by)
    }
}

struct Plain {
    size: u32,
}

impl Area for Plain {
    fn area(&self) -> u32 {
        self.size
    }
}

impl Grow for Plain {
    fn area(&self) -> u32 {
        self.size + 1
    }

    fn grow(&mut self, by: u32) -> u32 {
        self.size += by;
        self.size
    }

    fn reset(&mut self) {
        self.size = 0;
    }
}

impl Shape {
    fn area(&self) -> u32 {
        99
    }
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Empty => 0,
            Shape::Square(side) => side * side,
            Shape::Many { sides } => {
                let mut sum = 0;
                for side in sides {
                    sum += *side;
                }
                sum
            }
        }
    }
}

impl Grow for Shape {
    fn area(&self) -> u32 {
        Area::area(self) + 1000
    }

    fn grow(&mut self, by: u32) -> u32 {
        match self {
            Shape::Empty => {
                *self = Shape::Square(by);
                0
            }
            Shape::Square(side) => {
                *side += by;
                *side
            }
            Shape::Many { sides } => {
                sides.push(by);
                sides[0]
            }
        }
    }

    fn reset(&mut self) {
        *self = Shape::Empty;
    }
}

fn area_of(shape: &dyn Area) -> u32 {
    shape.area() + shape.value(2, (3, 5)) * 100
}

fn growing(kind: u32) -> Box<dyn Grow> {
    match kind % 4 {
        3 => Box::new(Plain { size: kind }),
        _ => Box::new(shapes::drawn(kind)),
    }
}

pub fn areas(a: u32) -> u32 {
    let shape = shapes::drawn(a);
    let behind: &dyn Area = &shape;
    area_of(&shape) + behind.area() * 7 + shape.area()
}

pub fn changed_in_order(a: u32) -> u32 {
    let mut grown = growing(a);
    let first = grown.grow(a + 1) + grown.grow_twice(2) * 10;
    let area = grown.area();
    grown.reset();
    first * 3 + area + grown.area() * 5
}

pub fn changed_alone(a: u32) -> u32 {
    let shape = shapes::drawn(a);
    let mut grown: Box<dyn Grow> = Box::new(shape.clone());
    let before = Grow::area(&shape);
    grown.grow(4);
    before + grown.area() * 3 + Area::area(&shape) * 7
}

pub fn kept_in_a_vec(a: u32) -> u32 {
    let mut all: Vec<Box<dyn Grow>> = Vec::new();
    let mut total = 0;
    for kind in 0..4 {
        all.push(growing(a + kind));
    }
    for index in 0..all.len() {
        total = total * 3 + all[index].grow(1);
    }
    for grown in &all {
        total += grown.area();
    }
    total
}

pub fn passed_to_a_trait(a: u32) -> u32 {
    let shape = shapes::drawn(a);
    let same = Plain {
        size: Area::area(&shape),
    };
    match shape.is_like(&same) && same.is_like(&shape) {
        true => area_of(&same),
        false => 0,
    }
}
