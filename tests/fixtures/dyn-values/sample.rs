pub trait Shape {
    fn area(&self) -> u32;

    fn doubled(&self) -> u32 {
        self.area() * 2
    }

    fn is_like(&self, other: &dyn Shape) -> bool {
        self.area() == other.area()
    }
}

pub trait Count {
    fn count(&self) -> u32;

    fn add(&mut self, by: u32) -> u32;

    fn add_twice(&mut self, by: u32) -> u32 {
        self.add(by) * 10 + self.add(by)
    }
}

#[derive(Clone)]
pub struct Square {
    pub side: u32,
}

impl Shape for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

pub struct Group {
    pub shapes: Vec<Box<dyn Shape>>,
    pub first: Option<Box<dyn Shape>>,
}

impl Shape for Group {
    fn area(&self) -> u32 {
        let mut area = 0;
        for shape in &self.shapes {
            area += shape.area();
        }
        match &self.first {
            Some(first) => area + first.doubled(),
            None => area,
        }
    }

    fn doubled(&self) -> u32 {
        self.area() + 1
    }
}

#[derive(Clone, Copy)]
pub enum Size {
    Small,
    Large,
}

impl Shape for Size {
    fn area(&self) -> u32 {
        match self {
            Size::Small => 1,
            Size::Large => 50,
        }
    }
}

impl Count for Size {
    fn count(&self) -> u32 {
        self.area()
    }

    fn add(&mut self, by: u32) -> u32 {
        if by > 2 {
            *self = Size::Large;
        }
        self.area()
    }
}

#[derive(Clone, Copy)]
pub struct Tally {
    pub total: u32,
}

impl Count for Tally {
    fn count(&self) -> u32 {
        self.total
    }

    fn add(&mut self, by: u32) -> u32 {
        self.total += by;
        self.total
    }
}

pub struct History {
    pub seen: Vec<u32>,
}

impl Count for History {
    fn count(&self) -> u32 {
        let mut count = 0;
        for seen in &self.seen {
            count += *seen;
        }
        count
    }

    fn add(&mut self, by: u32) -> u32 {
        self.seen.push(by);
        self.count()
    }
}

pub struct Node {
    pub value: u32,
    pub next: Option<Box<dyn Shape>>,
}

impl Shape for Node {
    fn area(&self) -> u32 {
        match &self.next {
            Some(next) => self.value + next.area(),
            None => self.value,
        }
    }
}

pub struct Desk {
    pub counter: Box<dyn Count>,
    pub used: u32,
}

impl Desk {
    pub fn new(counter: Box<dyn Count>) -> Self {
        Desk { counter, used: 0 }
    }

    pub fn use_it(&mut self, by: u32) -> u32 {
        self.used += 1;
        self.counter.add_twice(by) + self.used
    }

    pub fn counter(&self) -> &dyn Count {
        &*self.counter
    }
}

fn area_of(shape: &dyn Shape) -> u32 {
    shape.area()
}

fn count_of(count: &dyn Count) -> u32 {
    count.count()
}

pub fn made(side: u32) -> Box<dyn Shape> {
    if side == 0 {
        return Box::new(Size::Small);
    }
    if side > 5 {
        Box::new(Square { side: 5 })
    } else {
        Box::new(Square { side })
    }
}

fn square_of(side: u32) -> Square {
    Square { side }
}

pub fn made_of_calls(side: u32, squares: &[Square]) -> Box<dyn Shape> {
    let first = match squares.get(0) {
        Some(square) => square.clone(),
        None => square_of(side),
    };
    let shape: &dyn Shape = if side > 3 { &first } else { squares_first(squares) };
    if shape.area() > 9 {
        return Box::new(if side == 4 { square_of(2) } else { first.clone() });
    }
    Box::new(match squares.get(1) {
        Some(square) => square.clone(),
        None => square_of(side + 1),
    })
}

fn squares_first(squares: &[Square]) -> &Square {
    &squares[0]
}

pub fn chosen(kind: u32) -> Option<Box<dyn Count>> {
    match kind {
        0 => None,
        1 => Some(Box::new(Tally { total: 5 })),
        2 => Some(Box::new(Size::Small)),
        _ => Some(Box::new(History { seen: vec![kind] })),
    }
}

pub fn checked(kind: u32) -> Result<Box<dyn Count>, String> {
    match chosen(kind) {
        Some(count) => Ok(count),
        None => Err("none".to_string()),
    }
}

pub fn areas(side: u32) -> u32 {
    let square = Square { side };
    let by_reference = area_of(&square) + area_of(&Size::Large);
    let boxed = made(side);
    let group = Group {
        shapes: vec![Box::new(square.clone()), boxed, Box::new(Size::Small)],
        first: Some(Box::new(square)),
    };
    by_reference * 1000 + group.doubled() + area_of(&group)
}

pub fn pushed(side: u32) -> u32 {
    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
    for add in 0..side {
        shapes.push(Box::new(Square { side: add }));
    }
    shapes.push(made(side));
    let mut sum = 0;
    for shape in &shapes {
        sum += shape.doubled();
    }
    let last = shapes[shapes.len() - 1].area();
    let is_like = shapes[0].is_like(&Square { side: 0 });
    if is_like { sum * 100 + last } else { sum }
}

pub fn counted(kind: u32, by: u32) -> u32 {
    let mut count = match chosen(kind) {
        Some(count) => count,
        None => return 0,
    };
    let before = count.count();
    let sum = count.count() * 100 + count.add(by) * 10 + count.count();
    before + sum + count.add_twice(count.count()) + count_of(&*count)
}

pub fn copied(by: u32) -> u32 {
    let mut tally = Tally { total: 1 };
    let mut boxed: Box<dyn Count> = Box::new(tally);
    boxed.add(by);
    tally.add(1);
    boxed.count() * 10 + tally.count()
}

pub fn replaced(by: u32) -> u32 {
    let mut desk = Desk::new(Box::new(Tally { total: by }));
    let first = desk.use_it(1);
    desk.counter = Box::new(History { seen: vec![] });
    let second = desk.use_it(by);
    desk.counter.add(3);
    first * 1000 + second * 10 + desk.counter().count()
}

pub fn elements(by: u32, index: usize) -> u32 {
    let mut counts: Vec<Box<dyn Count>> = vec![Box::new(Tally { total: 1 }), Box::new(Size::Small)];
    let sum = counts[index].add(by) + counts[0].add(2);
    counts.push(Box::new(History { seen: vec![sum] }));
    counts[2].add(1);
    sum * 100 + counts[2].count() + counts[0].count()
}

pub fn nested(values: Vec<u32>) -> u32 {
    let mut first: Option<Box<dyn Shape>> = None;
    for value in values {
        let node = Node { value, next: first };
        first = Some(Box::new(node));
    }
    match first {
        Some(node) => node.area(),
        None => 0,
    }
}

fn same(shape: &dyn Shape) -> &dyn Shape {
    shape
}

pub fn of_two(first: u32, second: u32) -> u32 {
    let square = Square { side: first };
    let other: &dyn Shape = &Node {
        value: second,
        next: Some(Box::new(Square { side: 1 })),
    };
    let larger = if square.area() < other.area() {
        same(other)
    } else {
        same(&square)
    };
    larger.doubled()
}

pub fn question(kind: u32) -> Result<u32, String> {
    let mut count = checked(kind)?;
    Ok(count.add(1))
}
