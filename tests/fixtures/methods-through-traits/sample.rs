pub trait Area {
    fn area(&self) -> u32;

    fn doubled(&self) -> u32 {
        Self::area(self) + Area::area(self)
    }
}

pub trait Grow {
    fn grow(&mut self, by: u32) -> u32;

    fn grow_twice(&mut self, by: u32) -> u32 {
        Self::grow(self, by) * 10 + Grow::grow(self, by)
    }
}

pub trait Ended {
    fn end(self) -> u32;
}

#[derive(Clone)]
pub struct Square {
    side: u32,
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

impl Ended for Square {
    fn end(self) -> u32 {
        self.side + 7
    }
}

pub struct Pair<T> {
    first: T,
    count: u32,
}

impl<T> Area for Pair<T> {
    fn area(&self) -> u32 {
        self.count
    }
}

#[derive(Clone)]
pub enum Shape {
    Empty,
    Round(u32),
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Empty => 0,
            Shape::Round(radius) => 3 * radius,
        }
    }
}

impl Grow for Shape {
    fn grow(&mut self, by: u32) -> u32 {
        match self {
            Shape::Empty => *self = Shape::Round(by),
            Shape::Round(radius) => *radius += by,
        }
        self.area()
    }
}

impl Ended for Shape {
    fn end(self) -> u32 {
        Area::doubled(&self)
    }
}

fn noted(log: &mut Vec<u32>, value: u32) -> u32 {
    log.push(value);
    value + log.len() as u32
}

fn of_parameter<T: Area + Ended>(value: T) -> u32 {
    T::area(&value) + Area::area(&value) * 3 + <T as Area>::doubled(&value) * 5 + T::end(value)
}

fn of_dyn(value: &dyn Area) -> u32 {
    Area::area(value) + Area::doubled(value) * 2
}

pub fn areas(a: u32) -> u32 {
    let square = Square { side: a };
    let pair = Pair {
        first: a,
        count: a + 1,
    };
    let shape = Shape::Round(a);
    Area::area(&square)
        + <Square as Area>::doubled(&square)
        + Area::area(&pair) * pair.first
        + <Pair<u32> as Area>::doubled(&pair)
        + Area::area(&shape)
        + <Shape as Area>::doubled(&shape)
}

pub fn changed_in_order(a: u32) -> u32 {
    let mut log = Vec::new();
    let mut square = Square { side: a };
    let mut shape = Shape::Empty;
    let square_first = Grow::grow(&mut square, noted(&mut log, 2)) + square.side;
    let shape_last =
        noted(&mut log, a) + <Shape as Grow>::grow_twice(&mut shape, noted(&mut log, 5));
    let behind = &mut square;
    let twice = Grow::grow_twice(behind, 1) + <Square as Grow>::grow(behind, 1);
    square_first + shape_last * 100 + twice * 10000
}

pub fn set_by_a_written_type(a: u32) -> u32 {
    let mut pair = Pair {
        first: 250,
        count: a,
    };
    let mut boxed_first = 251;
    let boxed: Box<dyn Area> = Box::<Pair<u8>>::new(Pair {
        first: boxed_first,
        count: a + 1,
    });
    let area = <Pair<u8> as Area>::area(&pair) + boxed.area();
    for _ in 0..a {
        pair.first = pair.first ^ (pair.first << 1);
        boxed_first = boxed_first ^ (boxed_first << 1);
    }
    let end = |shape| <Shape as Ended>::end(shape);
    area + pair.first as u32 * 100 + boxed_first as u32 * 100000 + end(Shape::Round(a))
}

pub fn passed(a: u32) -> u32 {
    let square = Square { side: a };
    let boxed: Box<dyn Area> = Box::new(square.clone());
    of_parameter(square) + Area::area(&*boxed) * 7 + of_dyn(&*boxed)
}

pub fn ends(a: u32) -> u32 {
    let square = Some(Square { side: a });
    let shape = Some(Shape::Round(a));
    let of_square = square.map(Ended::end).unwrap_or(0);
    let of_shape = shape.map(<Shape as Ended>::end).unwrap_or(0);
    of_square + of_shape * 100 + Ended::end(Square { side: a }) + Ended::end(Shape::Empty)
}
