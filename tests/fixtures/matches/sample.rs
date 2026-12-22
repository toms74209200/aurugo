#[derive(Clone, Copy, PartialEq)]
pub enum Color {
    Red,
    Green,
    Blue,
}

pub enum Shape {
    Dot,
    Square(u8),
    Rectangle { width: u8, height: u8 },
    Painted(Color, &'static Shape),
    Named { name: String, is_round: bool },
}

pub enum Path {
    Curve(u8, u8, u8),
    Closed(),
    Open {},
    Unknown,
}

pub struct Frame {
    pub shape: Shape,
    pub margin: i8,
}

pub fn number(color: Color) -> u8 {
    match color {
        Color::Red => 1,
        Color::Green => 2,
        Color::Blue => 3,
    }
}

pub fn is_warm(color: &Color) -> bool {
    match color {
        Color::Red => true,
        Color::Green | Color::Blue => false,
    }
}

pub fn area(shape: &Shape) -> u8 {
    match shape {
        Shape::Dot => 0,
        Shape::Square(side) => side * side,
        Shape::Rectangle { width, height } => *width * *height,
        Shape::Painted(_, inside) => area(inside),
        Shape::Named { .. } => 100,
    }
}

pub fn first_arm(shape: Shape) -> u8 {
    match shape {
        Shape::Square(0) => 1,
        Shape::Square(1 | 2) | Shape::Rectangle { width: 1, .. } => 2,
        Shape::Square(side) | Shape::Rectangle { width: side, height: 1 } => side,
        Shape::Painted(Color::Red | Color::Green, Shape::Square(side)) => side - 1,
        Shape::Painted(color, Shape::Painted(_, Shape::Dot)) => number(color),
        Shape::Painted(..) => 5,
        Shape::Named { is_round: true, name } => match name.len() {
            0 => 6,
            length => if length == 3 { 60 } else { 61 },
        },
        Shape::Named { is_round: false, .. } => 7,
        Shape::Dot => 8,
        _ => 9,
    }
}

pub fn of_integer(value: i8) -> i16 {
    match value {
        -128 => 1,
        -0 => 2,
        1 | 2 | 1 => 3,
        2 => 4,
        127i8 => 5,
        other => match other / 2 {
            3 => -3,
            -0x5 => 5,
            _ => 0,
        },
    }
}

pub fn of_text(text: &str) -> &str {
    match text {
        "" => "empty",
        "\"\\\n" => "escaped",
        "é" | "日本" => text,
        _ => "other",
    }
}

pub fn of_bool(left: bool, right: bool) -> u8 {
    match left {
        true => match right {
            false => 1,
            true => 2,
        },
        false => 3,
    }
}

fn picked(first: bool, one: u8, other: u8) -> u8 {
    match first {
        true => one,
        _ => other,
    }
}

pub fn evaluated_once(a: u8, b: u8) -> u8 {
    a + match a * b {
        0 => 1 / b,
        1 => 7,
        product => product + picked(a < b, a, product),
    }
}

pub fn only_binding(a: u8, b: u8) -> u8 {
    let c = match a + b {
        sum => sum - 1,
    };
    let d = match a - b {
        _ => 1,
    };
    match c {
        c => c + d,
    }
}

pub fn in_operands(color: Color, shape: &Shape) -> bool {
    number(match color {
        Color::Blue => Color::Red,
        other => other,
    }) < match shape {
        Shape::Square(side) => *side,
        _ => 2,
    } && match color {
        Color::Red => false,
        _ => true,
    }
}

pub fn lazy(a: u8, b: u8) -> bool {
    b == 0
        || match a / b {
            0 | 1 => true,
            _ => false,
        }
}

pub fn names(color: Color, panic: u8) -> u8 {
    let variant = panic;
    let value = Shape::Square(variant);
    let isShapeDot = false;
    let asShapeSquare = match value {
        Shape::Square(variant) => variant,
        Shape::Dot => panic,
        Shape::Rectangle { width: value, height: unused } => value,
        Shape::Painted(value, shape) => area(shape) + number(value),
        Shape::Named { name: _, is_round: _ } => variant,
    };
    match (Shape::Rectangle { width: asShapeSquare, height: 0 }) {
        Shape::Rectangle { width: panic, height: 1 } => panic,
        Shape::Dot => 1,
        Shape::Rectangle { width: Blue, height } => {
            let string = Blue;
            string + height + picked(isShapeDot, 1, number(color))
        }
        _ => 0,
    }
}

pub fn fields(frame: &Frame) -> i8 {
    match frame.shape {
        Shape::Square(3) => match frame.margin {
            1 => 10,
            margin => margin - 1,
        },
        Shape::Named { is_round, .. } => match is_round {
            true => 1,
            false => -1,
        },
        _ => match &frame.shape {
            Shape::Named { name, .. } => 0,
            Shape::Square(side) => match side {
                4 => -4,
                _ => 0,
            },
            Shape::Painted(color, _) => match color {
                Color::Red => 20,
                _ => 21,
            },
            shape => match area(shape) {
                0 => 30,
                _ => 31,
            },
        },
    }
}

pub fn borrowed(shape: &Shape) -> i8 {
    match shape {
        Shape::Rectangle { width, height } => {
            if width == height {
                1
            } else {
                2
            }
        }
        Shape::Named { is_round, name } => {
            if !is_round && name == "round" {
                3
            } else {
                4
            }
        }
        Shape::Dot | Shape::Square(_) => 5,
        Shape::Painted(color, shape) => {
            if *color == Color::Red {
                -borrowed(shape)
            } else {
                6
            }
        }
    }
}

pub fn start(path: &Path) -> u8 {
    match path {
        | Path::Curve(first, ..) => *first,
        Path::Closed {} | Path::Open { .. } => 100,
        Path::Unknown {} => 101,
    }
}

pub fn end(path: Path) -> u8 {
    match path {
        Path::Curve(.., last) => last,
        Path::Closed() => 100,
        | Path::Open {} | Path::Unknown => 101,
    }
}

pub fn between(path: Path) -> u8 {
    match path {
        Path::Curve(1, .., 1) => 100,
        Path::Curve(.., 1, _) => 101,
        Path::Curve(| 2 | 3, .., last) => last,
        Path::Curve(_, middle, ..) => middle,
        Path::Closed(..) => 102,
        _ => 103,
    }
}

pub fn ends(path: Path) -> u8 {
    match path {
        Path::Curve(first, .., last) => first - last,
        Path::Curve(.., _, _, _) | Path::Closed() | Path::Open {} | Path::Unknown => 100,
    }
}
