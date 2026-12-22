mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Color, Drawing, Holder, List, Point, Shape, Units};

struct Shown<T>(T);

impl Display for Shown<Color> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.0 {
            Color::Red => "red",
            Color::DarkGreen => "dark green",
            Color::Blue => "blue",
        })
    }
}

impl Display for Shown<&Shape> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Shape::Dot => write!(f, "dot"),
            Shape::Square(side) => write!(f, "square {side}"),
            Shape::Line { from, to, r#type } => {
                write!(f, "line {} {} {} {} {}", from.x, from.y, to.x, to.y, Shown(*r#type))
            }
            Shape::Label(text, end) => write!(f, "label {text} {end}"),
            Shape::Empty {} => write!(f, "empty"),
        }
    }
}

impl Display for Shown<Shape> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Shown(&self.0).fmt(f)
    }
}

impl Display for Shown<&List> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            List::End => write!(f, "end"),
            List::Pair(first, rest) => write!(f, "{first}, {}", Shown(*rest)),
            List::Inside(Holder { list }) => write!(f, "holder of {}", Shown(*list)),
        }
    }
}

fn attempt<T: Display>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!("{what} stops: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}

fn shapes() -> Vec<Shape> {
    let line = |x, r#type| Shape::Line { from: Point { x, y: 2 }, to: Point { x: 3, y: 4 }, r#type };
    vec![
        Shape::Dot,
        Shape::Empty {},
        Shape::Square(0),
        Shape::Square(7),
        line(1, Color::Red),
        line(2, Color::Red),
        line(1, Color::Blue),
        Shape::Label("a".to_string(), "b"),
        Shape::Label("a".to_string(), "c"),
    ]
}

fn main() {
    set_hook(Box::new(|_| ()));
    for a in [false, true] {
        println!("dark {}", Shown(sample::dark(a)));
    }
    for color in [Color::Red, Color::DarkGreen, Color::Blue] {
        println!("is_red {}", sample::is_red(color));
    }
    for a in [0, 127, 128] {
        attempt("square", || Shown(sample::square(a)));
    }
    for (x, y) in [(1, 2), (3, 3), (28, 1), (1, 28), (28, 29), (-100, -100), (-29, 0)] {
        attempt("line", || Shown(sample::line(x, y)));
        attempt("order", || Shown(sample::order(x, y)));
    }
    println!("label {}", Shown(sample::label("text".to_string())));
    for a in shapes() {
        println!("literals {}", sample::literals(a.clone()));
        for b in shapes() {
            println!("same {}", sample::same(&a, &b));
            let first = sample::drawing_of(a.clone());
            println!("same_drawing {}", sample::same_drawing(first, &sample::drawing_of(b.clone())));
            let red = Drawing { color: Color::Red, shape: b };
            println!("same_drawing {}", sample::same_drawing(sample::drawing_of(a.clone()), &red));
        }
    }
    println!("between_literals {}", sample::between_literals());
    for a in [Units::Plain, Units::Braces {}, Units::Parentheses()] {
        println!("of_units {}", sample::of_units(a));
    }
    let list: &'static List = Box::leak(Box::new(sample::lists(&List::End)));
    println!("lists {}", Shown(list));
    let list: &'static List = Box::leak(Box::new(sample::lists(list)));
    println!("lists {}", Shown(list));
    println!("lists {}", Shown(&sample::lists(list)));
}
