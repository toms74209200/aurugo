#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Circle(i32),
    Rect { width: i32, height: i32 },
    Empty,
}

#[derive(Clone)]
struct Frame {
    shape: Shape,
    border: i32,
}

#[derive(Clone)]
enum Item {
    One(Shape),
    Two(Shape, Shape),
    Framed(Frame),
    Maybe(Option<Shape>),
    Many(Vec<Shape>),
    Text(String),
    Placed((i32, Shape)),
}

fn number(shape: &Shape) -> i32 {
    match shape {
        Shape::Circle(radius) => *radius,
        Shape::Rect { width, height } => width * 100 + height,
        Shape::Empty => -1,
    }
}

fn shown(item: &Item) -> String {
    match item {
        Item::One(shape) => format!("one {}", number(shape)),
        Item::Two(a, b) => format!("two {} {}", number(a), number(b)),
        Item::Framed(frame) => format!("framed {} {}", number(&frame.shape), frame.border),
        Item::Maybe(Some(shape)) => format!("maybe {}", number(shape)),
        Item::Maybe(None) => "nothing".to_string(),
        Item::Many(shapes) => {
            let mut text = "many".to_string();
            for shape in shapes {
                text += &format!(" {}", number(shape));
            }
            text
        }
        Item::Text(text) => format!("text {text}"),
        Item::Placed((place, shape)) => format!("placed {place} {}", number(shape)),
    }
}

fn increased(a: &mut i32) -> i32 {
    *a += 1;
    *a
}

fn both(a: &mut i32, b: &mut i32) -> i32 {
    *a += 1;
    *b += 2;
    *a * *b
}

fn grown(shape: &mut Shape) -> bool {
    match shape {
        Shape::Circle(radius) if *radius > 100 => {
            *radius = 0;
            return true;
        }
        Shape::Circle(radius) => *radius += 1,
        Shape::Rect { width, height } => {
            both(width, height);
        }
        other => *other = Shape::Circle(9),
    }
    false
}

fn changed(item: &mut Item) {
    match item {
        Item::Two(Shape::Circle(a), Shape::Circle(b)) => {
            let product = both(a, b);
            *a += product;
        }
        Item::Two(Shape::Circle(a), b) => {
            increased(a);
            grown(b);
            *b = Shape::Circle(*a);
            increased(a);
        }
        Item::Two(a, _) => {
            grown(a);
        }
        Item::One(shape) => {
            let by = if grown(shape) { 10 } else { 20 };
            if let Shape::Circle(radius) = shape {
                *radius += by;
            }
        }
        Item::Framed(Frame {
            shape: Shape::Rect { width, .. },
            border,
        }) => {
            *width += 1;
            *border += *width;
        }
        Item::Framed(frame) => {
            frame.border += 1;
            frame.shape = Shape::Rect {
                width: frame.border,
                height: 2,
            };
            let border = &mut frame.border;
            let again = &mut *border;
            increased(again);
            increased(border);
        }
        Item::Maybe(Some(Shape::Circle(radius))) => *radius *= 3,
        Item::Maybe(shape) => {
            *shape = Some(Shape::Circle(4));
            if let Some(shape) = shape {
                grown(shape);
            }
        }
        Item::Many(shapes) => {
            shapes.push(Shape::Circle(1));
            let mut i = 0;
            while i < shapes.len() {
                grown(&mut shapes[i]);
                i += 1;
            }
            if let Shape::Circle(radius) = &mut shapes[0] {
                *radius += 5;
            }
        }
        Item::Text(text) => {
            text.push_str("x");
            *text += "y";
        }
        Item::Placed((place, Shape::Circle(radius))) => {
            both(place, radius);
        }
        Item::Placed(placed) => {
            placed.0 += 1;
            placed.1 = Shape::Circle(placed.0);
        }
    }
}

pub fn enums() {
    let rect = Shape::Rect {
        width: 5,
        height: 6,
    };
    let items = vec![
        Item::One(Shape::Circle(1)),
        Item::One(Shape::Circle(101)),
        Item::One(rect),
        Item::Two(Shape::Circle(1), Shape::Circle(2)),
        Item::Two(Shape::Circle(1), rect),
        Item::Two(Shape::Empty, rect),
        Item::Framed(Frame {
            shape: rect,
            border: 2,
        }),
        Item::Framed(Frame {
            shape: Shape::Empty,
            border: 2,
        }),
        Item::Maybe(None),
        Item::Maybe(Some(Shape::Circle(3))),
        Item::Many(vec![Shape::Empty, rect]),
        Item::Text("a".to_string()),
        Item::Placed((1, Shape::Circle(1))),
        Item::Placed((1, Shape::Empty)),
    ];
    for item in &items {
        let mut once = item.clone();
        changed(&mut once);
        let mut twice = once.clone();
        changed(&mut twice);
        println!("{}, {}, {}", shown(item), shown(&once), shown(&twice));
    }
}

fn library(number: &mut Option<i32>, result: &mut Result<i32, String>) {
    match number {
        Some(n) if *n > 5 => *number = None,
        Some(n) => {
            *n += 1;
            increased(n);
        }
        None => *number = Some(1),
    }
    match result {
        Ok(n) => *n += 1,
        Err(text) => text.push('!'),
    }
}

fn either(result: &mut Result<i32, i32>) {
    let (Ok(n) | Err(n)) = result;
    *n += 1;
}

fn told(kind: &Shape, number: &mut Option<i32>) {
    match *kind {
        Shape::Circle(radius) => {
            if let Some(n) = number {
                *n += radius;
            }
        }
        _ => *number = None,
    }
}

pub fn options() {
    let mut number = Some(3);
    let mut good = Ok(1);
    let mut bad = Err("bad".to_string());
    library(&mut number, &mut good);
    println!("{}", number.unwrap());
    library(&mut number, &mut bad);
    println!("{}", number.unwrap());
    library(&mut number, &mut bad);
    println!("{} {}", number.is_none(), good.unwrap());
    if let Err(text) = &mut bad {
        text.push('?');
        println!("{text}");
    }
    let mut told_of = Some(1);
    told(&Shape::Circle(2), &mut told_of);
    println!("{}", told_of.unwrap());
    told(&Shape::Empty, &mut told_of);
    println!("{}", told_of.is_none());
    let mut result = Err(4);
    either(&mut result);
    println!("{}", result == Err(5));
}

fn parts(frame: &mut Frame) {
    let Frame { shape, border } = frame;
    *border += 1;
    *shape = Shape::Circle(*border);
}

fn pairs(pair: &mut (i32, bool)) {
    match pair {
        (1, true) => {}
        (n, is_set) if *n > 3 => {
            *n = 0;
            *is_set = !*is_set;
        }
        (n, _) => *n += 10,
    }
}

pub fn structs() {
    let mut frame = Frame {
        shape: Shape::Empty,
        border: 1,
    };
    parts(&mut frame);
    println!("{} {}", number(&frame.shape), frame.border);
    for pair in vec![(1, true), (4, true), (2, false)] {
        let mut pair = pair;
        pairs(&mut pair);
        println!("{} {}", pair.0, pair.1);
    }
    let (ref mut first, second) = (1, 2);
    *first += second;
    println!("{first}");
}

fn named(a: &mut i32) {
    match a {
        1 => {}
        2 => *a = 9,
        other => {
            *other += 1;
            increased(other);
        }
    }
}

pub fn numbers() {
    for start in 1..4 {
        let mut a = start;
        named(&mut a);
        let seen = match a {
            1 => 0,
            ref mut b => {
                *b += 1;
                *b
            }
        };
        let &mut copy = &mut a;
        a += 1;
        println!("{a} {seen} {copy}");
    }
}

fn owned(mut shape: Shape) -> i32 {
    let seen = match shape {
        Shape::Circle(ref mut radius) => {
            *radius += 1;
            *radius
        }
        mut other => {
            other = Shape::Circle(3);
            number(&other)
        }
    };
    seen * 1000 + number(&shape)
}

pub fn borrowed_by_name() {
    println!("{} {}", owned(Shape::Circle(4)), owned(Shape::Empty));
    if let Shape::Rect { width, height } = &mut (Shape::Rect {
        width: 1,
        height: 2,
    }) {
        *width += *height;
        println!("{width} {height}");
    }
    let mut shapes = vec![Shape::Circle(1), Shape::Circle(2)];
    let mut i = 0;
    match &mut shapes[i] {
        Shape::Circle(radius) => {
            i = 1;
            *radius = 7;
        }
        _ => {}
    }
    println!("{} {} {i}", number(&shapes[0]), number(&shapes[1]));
}

fn chained(item: &mut Item, limit: &mut Option<i32>) -> i32 {
    if let Item::One(shape) = item
        && let Shape::Circle(radius) = shape
        && let Some(limit) = limit
    {
        *limit += *radius;
        *radius += *limit;
        return *radius;
    }
    0
}

fn opened(item: &mut Item) -> i32 {
    let Item::One(Shape::Circle(radius)) = item else {
        return -5;
    };
    *radius += 1;
    increased(radius);
    *radius
}

fn counted_down(left: &mut Option<i32>, shape: &mut Shape) -> i32 {
    let mut turns = 0;
    while let Some(n) = left {
        *n -= 1;
        turns += 1;
        if *n < 0 {
            *left = None;
        }
    }
    while let Shape::Circle(radius) = shape {
        *radius -= 1;
        turns += 10;
        if *radius < 0 {
            *shape = Shape::Empty;
        }
    }
    turns
}

pub fn conditions() {
    let mut item = Item::One(Shape::Circle(1));
    let mut limit = Some(3);
    println!("{}", chained(&mut item, &mut limit));
    println!("{} {}", shown(&item), limit.unwrap());
    println!("{} {}", chained(&mut item, &mut None), opened(&mut item));
    println!("{} {}", shown(&item), opened(&mut Item::Maybe(None)));
    let mut shape = Shape::Circle(2);
    println!(
        "{} {}",
        counted_down(&mut limit, &mut shape),
        limit.is_none()
    );
    println!("{}", matches!(&mut shape, Shape::Empty));
}

impl Shape {
    fn scale(&mut self, by: i32) -> &mut Shape {
        match self {
            Shape::Circle(radius) => *radius *= by,
            Shape::Rect { width, height } => {
                *width *= by;
                *height *= by;
            }
            Shape::Empty => {}
        }
        self
    }

    fn shrink(&mut self) {
        if let Shape::Circle(radius) = self {
            *radius -= 1;
        }
    }
}

impl Item {
    fn shrink(&mut self) {
        match self {
            Item::One(shape) => shape.shrink(),
            Item::Many(shapes) => shapes[0].shrink(),
            _ => {}
        }
    }
}

pub fn methods() {
    let mut shape = Shape::Rect {
        width: 1,
        height: 2,
    };
    shape.scale(2).scale(3);
    println!("{}", number(&shape));
    let mut one = Item::One(Shape::Circle(5));
    let mut many = Item::Many(vec![Shape::Circle(5)]);
    let kept = one.clone();
    one.shrink();
    many.shrink();
    println!("{} {} {}", shown(&one), shown(&many), shown(&kept));
}

fn closed(shape: &mut Shape) -> i32 {
    let mut seen = 0;
    if let Shape::Circle(radius) = shape {
        let mut add = |by: i32| {
            *radius += by;
            *radius
        };
        seen = add(1) * 100 + add(2);
        *radius *= 2;
    }
    seen
}

pub fn closures() {
    let mut shape = Shape::Circle(1);
    println!("{} {}", closed(&mut shape), number(&shape));
    let mut left = Some(1);
    let mut add = |by: i32| {
        if let Some(n) = &mut left {
            *n += by;
        }
    };
    add(1);
    add(2);
    println!("{}", left.unwrap());
}

fn halved(a: &mut i32) -> Result<i32, String> {
    *a /= 2;
    if *a % 2 == 0 {
        Ok(*a)
    } else {
        Err(format!("{a} is odd"))
    }
}

fn halved_twice(shape: &mut Shape) -> Result<i32, String> {
    match shape {
        Shape::Circle(radius) => {
            halved(radius)?;
            let half = halved(radius)?;
            *radius += half;
            halved(radius)
        }
        Shape::Rect { width, height } => {
            *width = halved(height)?;
            Ok(*width + halved(width)?)
        }
        Shape::Empty => Ok(0),
    }
}

pub fn early_returns() {
    let rect = Shape::Rect {
        width: 1,
        height: 8,
    };
    for shape in vec![Shape::Circle(16), Shape::Circle(6), Shape::Circle(12), rect] {
        let mut shape = shape;
        match halved_twice(&mut shape) {
            Ok(half) => println!("{half} {}", number(&shape)),
            Err(text) => println!("{text} {}", number(&shape)),
        }
    }
}

enum Level {
    Low(i32),
    High { inner: Shape, extra: i32 },
}

fn deepened(level: &mut Level) -> i32 {
    match level {
        Level::High { inner, extra } => match inner {
            Shape::Circle(radius) => {
                *radius += *extra;
                *extra = halved(radius).unwrap_or(-1);
                *radius
            }
            Shape::Rect { width, .. } => {
                *width = 7;
                *extra
            }
            Shape::Empty => {
                *inner = Shape::Circle(9);
                0
            }
        },
        Level::Low(value) => {
            let value = value;
            *value += 1;
            *value
        }
    }
}

pub fn levels() {
    let rect = Shape::Rect {
        width: 1,
        height: 2,
    };
    let mut levels = vec![Level::Low(1)];
    for inner in vec![Shape::Circle(5), rect, Shape::Empty] {
        levels.push(Level::High { inner, extra: 3 });
    }
    let mut index = 0;
    while index < levels.len() * 2 {
        let count = levels.len();
        let level = &mut levels[index % count];
        let found = deepened(level);
        match level {
            Level::Low(value) => println!("{found} {value}"),
            Level::High { inner, extra } => println!("{found} {} {extra}", number(inner)),
        }
        index += 1;
    }
}

fn filled(radius: &mut i32) {
    *radius = 7;
}

fn radius_or_filled(from: &mut Shape, to: &mut Shape) -> i32 {
    match to {
        Shape::Circle(radius) => {
            let Shape::Circle(other) = from else {
                filled(radius);
                return 0;
            };
            *other
        }
        _ => -1,
    }
}

pub fn changes_in_else() {
    let mut to = Shape::Circle(1);
    println!("{} {}", radius_or_filled(&mut Shape::Circle(3), &mut to), number(&to));
    println!("{} {}", radius_or_filled(&mut Shape::Empty, &mut to), number(&to));
}
