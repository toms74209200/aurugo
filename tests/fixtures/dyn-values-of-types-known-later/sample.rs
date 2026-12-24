trait Area {
    fn area(&self) -> u32;
}

trait Grow {
    fn grow(&mut self, by: u32) -> u32;
}

#[derive(Clone)]
struct Square {
    side: u32,
}

#[derive(Clone)]
enum Shape {
    Empty,
    Many(Vec<u32>),
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

impl Grow for Square {
    fn grow(&mut self, by: u32) -> u32 {
        self.side += by;
        self.side
    }
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Empty => 1,
            Shape::Many(sides) => sides.len() as u32 + 10,
        }
    }
}

impl Grow for Shape {
    fn grow(&mut self, by: u32) -> u32 {
        match self {
            Shape::Empty => *self = Shape::Many(vec![by]),
            Shape::Many(sides) => sides.push(by),
        }
        self.area()
    }
}

fn area_of(shape: &dyn Area) -> u32 {
    shape.area()
}

fn grown(mut shape: Box<dyn Grow>, by: u32) -> u32 {
    shape.grow(by) * 100 + shape.grow(by)
}

fn drawn(a: u32) -> Shape {
    match a % 2 {
        0 => Shape::Empty,
        _ => Shape::Many(vec![a]),
    }
}

pub fn behind_a_reference(a: u32) -> u32 {
    let (mut squares, mut shapes) = (Vec::new(), Vec::new());
    let mut total = 0;
    for _ in 0..3 {
        match squares.get(0) {
            Some(square) => total += area_of(square),
            None => total += 1000,
        }
        match shapes.get(0) {
            Some(shape) => total += area_of(shape) * 100000,
            None => {}
        }
        squares.push(Square { side: a });
        shapes.push(drawn(a));
    }
    total
}

pub fn by_reference(a: u32) -> u32 {
    let (mut squares, mut shapes) = (Vec::new(), Vec::new());
    let mut total = 0;
    for turn in 0..3 {
        if let Some(square) = squares.pop() {
            total += area_of(&square);
        }
        if let Some(shape) = shapes.pop() {
            let shown: &dyn Area = &shape;
            total += shown.area() * 1000;
        }
        squares.push(Square { side: a + turn });
        shapes.push(drawn(a + turn));
    }
    total
}

pub fn boxed(a: u32) -> u32 {
    let (mut square, mut shape) = (None, None);
    let mut total = 0;
    for turn in 0..3 {
        match square {
            Some(square) => total += grown(Box::new(square), turn),
            None => total += 7,
        }
        if let Some(shape) = shape {
            let kept: Box<dyn Area> = Box::new(shape);
            total += kept.area() * 10000;
        }
        square = Some(Square { side: a });
        shape = Some(drawn(a + turn));
    }
    total
}

pub fn in_a_loop(a: u32) -> u32 {
    let mut shapes = Vec::new();
    let mut total = 0;
    for turn in 0..3 {
        for shape in &shapes {
            total += area_of(shape) * turn;
        }
        shapes.push(drawn(a + turn));
    }
    for shape in &shapes {
        total = total * 2 + Area::area(shape);
    }
    total
}
