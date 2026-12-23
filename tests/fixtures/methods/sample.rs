pub struct Point {
    pub x: u32,
    pub y: u32,
}

impl Point {
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }

    pub fn origin() -> Point {
        Self::new(0, 0)
    }

    pub fn sum(&self) -> u32 {
        self.x + self.y
    }

    pub fn is_large(&self) -> bool {
        self.sum() > 5
    }

    pub fn plus(&self, other: &Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    pub fn x(&self) -> u32 {
        self.x
    }

    pub fn into_y(self) -> u32 {
        self.y
    }

    pub fn with_x(mut self, x: u32) -> Self {
        self.x = x;
        self
    }
}

impl Point {
    fn scaled(self, by: u32) -> Self {
        Point {
            x: self.x * by,
            y: self.y * by,
        }
    }

    pub fn distance(&self, other: &Point) -> u32 {
        apart(self.x, other.x) + apart(self.y, other.y)
    }

    pub fn nothing(&self) {}

    pub fn nothing_at_all() {}
}

fn apart(a: u32, b: u32) -> u32 {
    if a > b { a - b } else { b - a }
}

#[derive(Clone, PartialEq)]
pub struct Shelf {
    pub label: String,
    pub books: Vec<u32>,
}

impl Shelf {
    pub fn labeled(label: &str) -> Shelf {
        Shelf {
            label: label.to_string(),
            books: Vec::new(),
        }
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn books(&self) -> &[u32] {
        &self.books
    }

    pub fn with(mut self, book: u32) -> Self {
        self.books.push(book);
        self
    }

    pub fn sum(&self) -> u32 {
        let mut sum = 0;
        for book in &self.books {
            sum += *book;
        }
        sum
    }

    pub fn first(&self) -> Option<u32> {
        match self.books.get(0) {
            Some(book) => Some(*book),
            None => None,
        }
    }

    pub fn same(&self, other: &Shelf) -> bool {
        self == other
    }

    fn sum_from(&self, index: usize) -> u32 {
        if index == self.books.len() {
            return 0;
        }
        self.books[index] + self.sum_from(index + 1)
    }

    fn taken(self) -> Vec<u32> {
        self.books
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    pub fn first() -> Self {
        Self::Red
    }

    pub fn next(self) -> Self {
        match self {
            Self::Red => Self::Green,
            Light::Yellow => Light::Red,
            Self::Green => Self::Yellow,
        }
    }

    pub fn is_red(&self) -> bool {
        *self == Light::Red
    }

    pub fn seconds(&self) -> u32 {
        match *self {
            Light::Red | Light::Green => 30,
            Light::Yellow => 3,
        }
    }
}

pub enum Shape {
    Empty,
    Square(u32),
    Rectangle { width: u32, height: u32 },
}

impl Shape {
    pub fn with_side(side: u32) -> Self {
        Self::Square(side)
    }

    pub fn area(&self) -> u32 {
        match self {
            Self::Empty => 0,
            Self::Square(side) => *side * *side,
            Self::Rectangle { width, height } => *width * *height,
        }
    }

    pub fn widened(self, by: u32) -> Self {
        match self {
            Shape::Empty => Self::Empty,
            Shape::Square(side) => Self::Rectangle {
                width: side + by,
                height: side,
            },
            Self::Rectangle { width, height } => Shape::Rectangle {
                width: width + by,
                height,
            },
        }
    }

    pub fn is_larger(&self, other: &Self) -> bool {
        self.area() > other.area()
    }

    pub fn nothing(&self) {}
}

pub struct Node {
    pub value: u32,
    pub next: Vec<Node>,
}

impl Node {
    pub fn depth(&self) -> u32 {
        let mut most = 0;
        for next in &self.next {
            let depth = next.depth();
            if depth > most {
                most = depth;
            }
        }
        most + 1
    }
}

pub fn of_point(x: u32, y: u32) -> u32 {
    let point = Point::new(x, y);
    point.nothing();
    Point::nothing_at_all();
    Point::nothing(&point);
    point.sum() * 1000 + point.x() * 10 + point.into_y()
}

pub fn of_call(x: u32, y: u32) -> u32 {
    Point::new(x, y).plus(&Point::origin()).scaled(3).with_x(1).sum()
}

pub fn of_literal(x: u32) -> u32 {
    if (Point { x, y: 1 }).is_large() {
        return (Point { x, y: 2 }).into_y();
    }
    Shape::with_side(x).area() + (Shape::Square(x)).area() + Light::Yellow.seconds()
}

pub fn with_path(x: u32, y: u32) -> u32 {
    let point = Point::new(x, y);
    Point::distance(&point, &Point::new(3, 3)) + Point::sum(&point) + Point::into_y(point)
}

pub fn of_reference(point: &Point, shelf: &Shelf, shape: &Shape) -> u32 {
    point.sum() + (*point).sum() + shelf.sum() + shape.area() + Shape::area(shape)
}

pub fn of_field(shelf: Shelf) -> usize {
    shelf.label().len() + shelf.label.len() + shelf.books().len()
}

pub fn of_elements(points: &[Point], index: usize) -> u32 {
    let mut sum = points[index].sum();
    for point in points {
        sum += point.distance(&points[0]);
    }
    sum
}

pub fn of_shelf(a: u32, b: u32) -> bool {
    let shelf = Shelf::labeled("a").with(a);
    let other = shelf.clone().with(b);
    let sums = shelf.sum() + other.sum() == other.sum_from(0) + a;
    sums && !shelf.same(&other) && other.taken().len() == 2
}

pub fn first(a: u32) -> u32 {
    match Shelf::labeled("").with(a).with(1).first() {
        Some(b) => b,
        None => 0,
    }
}

pub fn lights(count: u32) -> u32 {
    let mut light = Light::first();
    let mut seconds = 0;
    for _ in 0..count {
        seconds += light.seconds();
        light = light.next();
    }
    if light.is_red() { seconds } else { seconds * 100 }
}

pub fn of_shape(side: u32, by: u32) -> u32 {
    let shape = Shape::with_side(side).widened(by);
    shape.nothing();
    let larger = shape.is_larger(&Shape::Square(side));
    if larger { shape.widened(1).area() } else { 0 }
}

pub fn in_order(a: u32) -> u32 {
    Point::new(a, a).with_x(a - 1).plus(&Point::new(a - 2, 1)).sum()
}

pub fn in_question(a: Option<Point>) -> Option<u32> {
    Some(a?.scaled(2).sum())
}

pub fn depth() -> u32 {
    let leaf = Node {
        value: 1,
        next: Vec::new(),
    };
    let inner = Node {
        value: 2,
        next: vec![leaf],
    };
    let node = Node {
        value: 3,
        next: vec![inner],
    };
    node.depth()
}
