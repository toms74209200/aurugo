#[derive(Clone)]
enum Shape {
    Empty,
    Circle(u8),
    Rectangle { width: u8, height: Option<u8> },
}

#[derive(Clone, Copy)]
pub struct Node {
    pub value: u8,
    pub next: Option<&'static Node>,
}

struct Pair {
    first: Option<String>,
    shape: Shape,
}

pub fn make_node(value: u8, next: Option<&'static Node>) -> Node {
    Node { value, next }
}

fn half(a: u8) -> Option<u8> {
    println!("half {a}");
    if a % 2 == 0 { Some(a / 2) } else { None }
}

fn small(a: u8) -> Result<u8, String> {
    println!("small {a}");
    if a < 10 { Ok(a) } else { Err(format!("{a} is large")) }
}

fn statement(a: Option<u8>) {
    if let Some(b) = a {
        println!("some {b}");
    }
    if let None = a {
        println!("none");
    }
    if let Some(1 | 3) = a {
        println!("one or three");
    } else {
        println!("another");
    }
}

fn value(a: Option<u8>) -> u8 {
    let b = if let Some(b) = a { b } else { 100 };
    b / 2
}

fn of_call(a: u8) -> u8 {
    if let Some(b) = half(a) { b } else { a }
}

fn else_ifs(a: &Result<u8, String>, b: Option<char>, c: u8) -> String {
    if let Ok(0) = a {
        "zero".to_string()
    } else if c == 7 {
        "seven".to_string()
    } else if let Some(d @ 'a'..='f') = b {
        format!("letter {d}")
    } else if let Err(e) = a {
        e.clone()
    } else if let Ok(d) = small(c) && d > 1 {
        format!("small {d}")
    } else {
        "nothing".to_string()
    }
}

fn of_enum(shape: &Shape) -> u8 {
    if let Shape::Circle(a) | Shape::Rectangle { width: a, .. } = shape {
        *a
    } else if let Shape::Empty = shape {
        0
    } else {
        1
    }
}

fn of_parts(pair: &Pair) -> String {
    if let Pair { first: Some(name), shape: Shape::Rectangle { width, height: Some(height) } } = pair {
        format!("{name} {width} {height}")
    } else if let Some(ref name) = pair.first {
        name.clone()
    } else {
        String::new()
    }
}

fn of_tuple(a: u8, b: u8) -> u8 {
    if let (Some(c), Some(d)) = (half(a), half(b)) { c + d } else { 0 }
}

fn chain(a: Option<u8>, b: Option<u8>) -> u8 {
    if let Some(c) = a && c > 2 && let Some(d) = b && d != c { c + d * 3 } else { 200 }
}

fn chain_of_calls(a: Option<u8>, is_on: bool) -> String {
    let text = if is_on && let Some(b) = a && let Some(c) = half(b) && let Ok(d) = small(c) {
        format!("{b} {c} {d}")
    } else {
        "another".to_string()
    };
    text + "."
}

fn chain_without_else(a: Option<u8>) {
    if let Some(b) = a && let Some(c) = half(b) && c != 3 {
        println!("{b} {c}");
    }
}

fn chain_with_else(a: Option<u8>) {
    if let Some(b) = a && let Err(e) = small(b) {
        println!("error {e}");
    } else {
        println!("no error");
    }
}

fn chain_that_returns(a: Option<u8>) -> u8 {
    if let Some(b) = a && let Some(c) = half(b) {
        return c;
    } else {
        println!("no half");
    }
    if let Some(b) = a && b > 4 { return b } else { return 0 }
}

fn chain_shadowing(a: Option<Option<u8>>) -> u8 {
    if let Some(a) = a && let Some(a) = a && let b = a + 1 && let Some(a) = half(b) { a } else { 90 }
}

fn chain_with_change(mut a: Option<u8>) -> u8 {
    if let Some(b) = a
        && {
            a = Some(b + 1);
            true
        }
        && let Some(c) = a
        && c > b
    {
        c + b * 3
    } else {
        0
    }
}

fn changed_only(a: Option<u8>) -> u8 {
    if let Some(mut b) = a && b > 0 {
        b = 5;
        1
    } else if let Some(mut b) = a {
        b += 7;
        b
    } else {
        2
    }
}

fn chain_of_enums(shape: &Shape, pair: &Pair) -> u8 {
    if let Shape::Rectangle { width, height: Some(height) } = shape
        && let Shape::Circle(radius) = &pair.shape
        && radius > width
    {
        *height
    } else {
        0
    }
}

fn chain_of_alternatives(a: Result<u8, u8>, b: u8) -> u8 {
    if let Ok(c) | Err(c) = a && c > b { c } else { 0 }
}

fn second(node: &Node) -> u8 {
    if let Some(next) = node.next && let Some(last) = next.next { last.value } else { node.value }
}

fn always(a: u8) -> u8 {
    let b = if let c = a + 1 { c } else { a };
    if let (c, 3) = (b, a) { c } else { 0 }
}

fn in_loop(numbers: &[Option<u8>]) -> u8 {
    let mut sum = 0;
    for number in numbers {
        if let Some(0) = number {
            continue;
        }
        if let Some(n) = number && let None = half(*n) { sum += n } else { break }
    }
    sum
}

fn by_early_return(a: Option<u8>) -> Option<u8> {
    if let Some(b) = half(a?) && b > 1 { half(b) } else { Some(77) }
}

fn or_before(a: bool, b: bool, c: Option<u8>) -> u8 {
    if (a || b) && let Some(d) = c { d } else { 0 }
}

pub fn of_options() {
    for a in vec![None, Some(1), Some(2), Some(3), Some(6), Some(8), Some(12), Some(40)] {
        statement(a);
        println!("value {}", value(a));
        for b in vec![None, Some(1), Some(6)] {
            println!("chain {}", chain(a, b));
        }
        for is_on in vec![true, false] {
            println!("chain_of_calls {}", chain_of_calls(a, is_on));
        }
        chain_without_else(a);
        chain_with_else(a);
        println!("chain_that_returns {}", chain_that_returns(a));
        println!("chain_shadowing {}", chain_shadowing(Some(a)));
        println!("chain_with_change {}", chain_with_change(a));
        println!("changed_only {}", changed_only(a));
        if let Some(b) = by_early_return(a) {
            println!("by_early_return {b}");
        }
    }
    println!("chain_shadowing {}", chain_shadowing(None));
    println!("changed_only {}", changed_only(Some(0)));
}

pub fn of_numbers() {
    for a in 0..5 {
        println!("of_call {}", of_call(a));
        println!("of_tuple {}", of_tuple(a, 2));
        println!("always {}", always(a));
    }
    println!("in_loop {}", in_loop(&vec![Some(1), Some(0), Some(5), Some(4), Some(3)]));
    println!("in_loop {}", in_loop(&vec![Some(1), None, Some(3)]));
    for (a, b) in vec![(true, false), (false, true), (false, false)] {
        println!("or_before {}", or_before(a, b, Some(1)));
    }
    for (a, b) in vec![(Ok(3), 2), (Err(3), 2), (Ok(3), 3), (Err(3), 3)] {
        println!("chain_of_alternatives {}", chain_of_alternatives(a, b));
    }
}

pub fn of_results() {
    for a in vec![Ok(0), Ok(1), Err("bad".to_string())] {
        for b in vec![None, Some('b'), Some('z')] {
            for c in vec![1, 5, 7, 20] {
                println!("else_ifs {}", else_ifs(&a, b, c));
            }
        }
    }
}

pub fn of_shapes() {
    let rectangle = Shape::Rectangle { width: 4, height: None };
    let shapes = vec![
        Shape::Empty,
        Shape::Circle(5),
        Shape::Circle(3),
        rectangle,
        Shape::Rectangle { width: 4, height: Some(9) },
    ];
    for shape in &shapes {
        println!("of_enum {}", of_enum(shape));
        for first in vec![None, Some("name".to_string())] {
            let pair = Pair { first, shape: shape.clone() };
            println!("of_parts {}", of_parts(&pair));
            for shape in &shapes {
                println!("chain_of_enums {}", chain_of_enums(shape, &pair));
            }
        }
    }
}

pub fn of_nodes(one: &'static Node, two: &'static Node) {
    println!("second {}", second(one));
    println!("second {}", second(two));
    println!("second {}", second(&Node { value: 3, next: Some(two) }));
}
