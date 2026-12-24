#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Dot(Point),
    Named { name: String, sides: u8 },
    Empty,
}

pub struct Held {
    pub shape: Option<Shape>,
    pub names: Option<Vec<String>>,
    pub read: Result<Vec<u8>, String>,
}

pub struct Slot {
    value: u8,
}

impl Slot {
    pub fn new(value: u8) -> Self {
        Slot { value }
    }

    pub fn is_some(&self) -> u8 {
        self.value
    }

    pub fn unwrap(&self) -> String {
        "own".to_string()
    }

    pub fn unwrap_or(&self, other: u8) -> u8 {
        self.value / 2 + other
    }

    pub fn as_ref(&self) -> &u8 {
        &self.value
    }

    pub fn ok(self) -> bool {
        self.value > 1
    }
}

pub fn holds(a: Option<u8>, r: &Result<u8, String>) -> u8 {
    let mut found = 0;
    if a.is_some() {
        found += 1;
    }
    if a.is_none() && r.is_ok() {
        found += 2;
    }
    if !r.is_err() || !a.is_none() {
        found += 4;
    }
    let held = (&a).is_some() == first(&vec![]).is_some();
    if held { found + 8 } else { found }
}

fn first(items: &[u8]) -> Option<&u8> {
    items.get(0)
}

pub struct Log {
    pub values: Vec<u8>,
}

impl Log {
    fn traced(&mut self, value: u8) -> u8 {
        self.values.push(value);
        value
    }

    fn maybe(&mut self, value: u8) -> Option<u8> {
        self.values.push(value);
        if value > 5 { None } else { Some(value) }
    }
}

pub fn in_order(value: u8) -> Log {
    let mut log = Log { values: vec![] };
    let one = log.maybe(value).unwrap_or(log.traced(10));
    let two = log.maybe(one).ok_or(log.traced(20)).unwrap_or(log.traced(30));
    let mut kept = log.maybe(two);
    let three = kept.unwrap_or({
        kept = None;
        40
    });
    log.traced(three);
    log.traced(kept.unwrap_or(50));
    log
}

pub fn chained(a: Option<u8>, limit: u8) -> Result<u8, &'static str> {
    let value = a.ok_or("nothing")?;
    let less = checked(value, limit).ok_or("too much")?;
    let again = Some(less).ok_or(1u8).ok().unwrap_or(0);
    Ok(again)
}

fn checked(value: u8, limit: u8) -> Option<u8> {
    if value > limit { None } else { Some(limit - value) }
}

pub fn shapes(a: Option<Shape>) -> Shape {
    a.unwrap_or(Shape::Named {
        name: "none".to_string(),
        sides: 3,
    })
}

pub fn failed(a: Option<Point>) -> Result<Point, Shape> {
    a.ok_or(Shape::Dot(Point { x: 1, y: 2 }))
}

pub fn unknown(a: Option<Point>) -> Result<Point, Shape> {
    a.ok_or(Shape::Empty)
}

pub fn points(a: Option<Point>, r: Result<Point, u8>) -> Point {
    let one = a.unwrap_or(Point { x: 7, y: 8 });
    let two = r.unwrap_or(Point { x: 9, y: 10 });
    Point { x: one.x, y: two.y }
}

pub fn parts(r: Result<u8, String>) -> (Option<u8>, Option<String>) {
    (r.clone().ok(), r.err())
}

pub fn numbers(a: Option<f32>, b: Option<char>, c: Option<i64>) -> (f32, char, Result<i64, f32>) {
    (a.unwrap_or(1.5), b.unwrap_or('é'), c.ok_or(2.5))
}

pub fn sides(held: &Held) -> u8 {
    let shape = held.shape.as_ref();
    match shape {
        Some(Shape::Named { sides, .. }) => *sides,
        Some(Shape::Dot(point)) => point.x,
        Some(Shape::Empty) => 0,
        None => 100,
    }
}

pub fn borrowed(held: &Held, others: &[String]) -> String {
    let read = held.read.as_ref();
    let bytes = read.unwrap_or(&held.read.as_ref().ok().cloned().unwrap_or(vec![1])).len();
    let names = held.names.as_deref().unwrap_or(others);
    if let Err(error) = held.read.as_ref() {
        return format!("{error} {bytes}");
    }
    let mut all = format!("{bytes}");
    for name in names {
        all += name;
    }
    all
}

impl Held {
    pub fn copies(&mut self) -> (Option<Vec<String>>, usize) {
        let mut names = self.names.as_ref().cloned();
        if let Some(mut inside) = names.clone() {
            inside.push("more".to_string());
            names = Some(inside);
        }
        if let Some(shape) = &self.shape
            && let Shape::Named { sides, .. } = shape
        {
            names = Some(vec![format!("{sides}")]);
        }
        let count = self.names.as_ref().unwrap_or(&vec![]).len();
        self.names = names.clone();
        (names, count)
    }
}

pub fn text(a: Option<String>, b: &'static str) -> String {
    let short = a.as_deref().unwrap_or(b);
    if short.is_empty() { "empty".to_string() } else { short.to_string() }
}

pub fn found(items: &[u8], points: &[Point]) -> (Option<u8>, Option<Point>, u8) {
    let byte = items.get(0).copied();
    let point = points.get(1).cloned();
    (byte, point, *items.get(1).unwrap_or(&9))
}

pub fn or_other<T: Clone>(a: &Option<T>, other: &T) -> T {
    match a.is_some() {
        true => a.as_ref().unwrap_or(other).clone(),
        false => a.clone().unwrap_or(other.clone()),
    }
}

pub fn nested(a: Option<Option<u8>>) -> u8 {
    if a.unwrap_or(None).is_none() { 0 } else { a.unwrap_or(Some(1)).unwrap_or(2) }
}

pub fn unit(a: Option<()>) -> bool {
    a.unwrap_or(());
    let _ = a.is_some();
    a.ok_or(()).is_ok()
}

pub fn own(value: u8) -> (u8, String, u8, u8, bool) {
    let slot = Slot::new(value);
    let read = *slot.as_ref();
    (slot.is_some(), slot.unwrap(), slot.unwrap_or(1), read, slot.ok())
}
