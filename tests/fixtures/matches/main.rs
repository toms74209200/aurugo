mod sample;

use sample::{Color, Frame, Path, Shape};

const COLORS: [Color; 3] = [Color::Red, Color::Green, Color::Blue];

fn shapes() -> Vec<Shape> {
    static DOT: Shape = Shape::Dot;
    static SQUARE: Shape = Shape::Square(9);
    static RED_DOT: Shape = Shape::Painted(Color::Red, &DOT);
    static BLUE_SQUARE: Shape = Shape::Painted(Color::Blue, &SQUARE);
    let mut shapes = vec![Shape::Dot];
    shapes.extend((0..6).map(Shape::Square));
    for (width, height) in [(1, 1), (1, 7), (7, 1), (3, 4), (4, 4)] {
        shapes.push(Shape::Rectangle { width, height });
    }
    for color in COLORS {
        for inside in [&DOT, &SQUARE, &RED_DOT, &BLUE_SQUARE] {
            shapes.push(Shape::Painted(color, inside));
        }
    }
    for (name, is_round) in [("", true), ("abc", true), ("round", true), ("round", false)] {
        let name = name.to_string();
        shapes.push(Shape::Named { name, is_round });
    }
    shapes
}

fn paths() -> Vec<Path> {
    let mut paths = vec![Path::Closed(), Path::Open {}, Path::Unknown];
    for (first, middle, last) in [(9, 5, 7), (1, 4, 1), (8, 1, 6), (2, 7, 0), (3, 6, 2)] {
        paths.push(Path::Curve(first, middle, last));
    }
    paths
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    for color in COLORS {
        println!("number {}", sample::number(color));
        println!("is_warm {}", sample::is_warm(&color));
        println!("names {}", sample::names(color, 5));
        for shape in &shapes() {
            println!("in_operands {}", sample::in_operands(color, shape));
        }
    }
    for shape in shapes() {
        println!("area {}", sample::area(&shape));
        println!("borrowed {}", sample::borrowed(&shape));
        println!("first_arm {}", sample::first_arm(shape));
    }
    for margin in [1, 2, -3] {
        for shape in shapes() {
            println!("fields {}", sample::fields(&Frame { shape, margin }));
        }
    }
    for path in &paths() {
        println!("start {}", sample::start(path));
    }
    for path in paths() {
        println!("end {}", sample::end(path));
    }
    for path in paths() {
        println!("between {}", sample::between(path));
    }
    for path in paths() {
        println!("ends {}", sample::ends(path));
    }
    for value in i8::MIN..=i8::MAX {
        println!("of_integer {}", sample::of_integer(value));
    }
    for text in ["", "\"\\\n", "é", "日本", "e"] {
        println!("of_text {}", sample::of_text(text));
    }
    for left in [false, true] {
        for right in [false, true] {
            println!("of_bool {}", sample::of_bool(left, right));
        }
    }
    for (a, b) in [(0, 1), (1, 1), (2, 3), (3, 2)] {
        println!("evaluated_once {}", sample::evaluated_once(a, b));
    }
    for (a, b) in [(1, 0), (1, 1), (9, 3)] {
        println!("only_binding {}", sample::only_binding(a, b));
        println!("lazy {}", sample::lazy(a, b));
    }
    let stops: [fn() -> u8; 3] = [
        || sample::only_binding(0, 1),
        || sample::only_binding(0, 0),
        || sample::evaluated_once(1, 0),
    ];
    for stop in stops {
        println!("stops {}", std::panic::catch_unwind(stop).is_err());
    }
}
