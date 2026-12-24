#[derive(Clone, Copy, PartialEq)]
struct Point {
    name: &'static str,
    x: u8,
}
fn x_of(point: &Point) -> u8 {
    point.x
}
fn x_of_copy(point: Point) -> u8 {
    point.x
}
impl Point {
    fn rename(&mut self) {
        self.name = "bbb";
    }
    fn x(&self) -> u8 {
        self.x
    }
    fn sum(&mut self, is_renamed: bool) -> u8 {
        let sum = || {
            let own = *self;
            let more = || self.x() + x_of(self) + x_of_copy(*self);
            let x = &self.x;
            println!("{} {}", self.name, self.x);
            let taken = match *self {
                Point { x, .. } => x,
            };
            if *self == (Point { name: "a", x: 1 }) {
                own.x + more()
            } else {
                *x + taken + 100
            }
        };
        if is_renamed {
            self.rename();
            self.x = 2;
            0
        } else {
            sum() + sum()
        }
    }
    fn after(&mut self) -> usize {
        let own = || {
            let own = *self;
            own.name.len()
        };
        let outer = || own();
        let size = outer();
        self.rename();
        size * 10 + self.name.len()
    }
}
#[derive(PartialEq)]
enum Shape {
    Dot(u8),
    Empty,
}
impl Shape {
    fn size(&self) -> u8 {
        match self {
            Shape::Dot(size) => *size,
            Shape::Empty => 9,
        }
    }
    fn clear(&mut self) {
        *self = Shape::Empty;
    }
    fn seen(&mut self, is_cleared: bool) -> u8 {
        let mut matched = || match self {
            Shape::Dot(size) => *size,
            Shape::Empty => 8,
        };
        if is_cleared {
            self.clear();
            0
        } else {
            matched() + matched()
        }
    }
    fn sizes(&mut self, is_cleared: bool) -> u8 {
        let is_empty = || *self == Shape::Empty || matches!(self, Shape::Dot(0));
        let sizes = || if is_empty() { 0 } else { self.size() };
        if is_cleared {
            *self = Shape::Dot(0);
            0
        } else {
            sizes()
        }
    }
    fn after(&mut self) -> u8 {
        let size = || self.size();
        let outer = || size();
        let found = outer();
        *self = Shape::Empty;
        found * 10 + self.size()
    }
}
struct List {
    items: Vec<u8>,
    name: &'static str,
}
impl List {
    fn total(&mut self, is_replaced: bool) -> usize {
        let total = || {
            let mut total = 0;
            for item in &self.items {
                total += *item as usize;
            }
            let items = &self.items;
            total + items.len() + self.name.len()
        };
        if is_replaced {
            self.items.push(3);
            *self = List {
                items: vec![1],
                name: "bbb",
            };
            0
        } else {
            total()
        }
    }
}
pub fn run() {
    let mut point = Point { name: "a", x: 1 };
    println!(
        "{} {} {}",
        point.sum(false),
        point.sum(true),
        point.sum(false)
    );
    let mut point = Point { name: "a", x: 1 };
    println!("{}", point.after());
    let mut shape = Shape::Dot(2);
    println!("{} {}", shape.seen(false), shape.sizes(false));
    println!("{} {}", shape.seen(true), shape.seen(false));
    println!("{} {}", shape.sizes(true), shape.sizes(false));
    let mut shape = Shape::Dot(3);
    println!("{}", shape.after());
    let mut list = List {
        items: vec![1, 2],
        name: "a",
    };
    println!(
        "{} {} {}",
        list.total(false),
        list.total(true),
        list.total(false)
    );
}
