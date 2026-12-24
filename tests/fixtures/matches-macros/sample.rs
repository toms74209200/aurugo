enum Shape {
    Empty,
    Circle(u8),
    Rectangle { width: u8, height: Option<u8> },
}

enum Color {
    Red,
    Green,
    Blue,
}

fn half(a: u8) -> Option<u8> {
    println!("half {a}");
    if a % 2 == 0 { Some(a / 2) } else { None }
}

fn matches(a: u8) -> bool {
    a == 200
}

fn small(a: Option<u8>) -> bool {
    matches!(a, Some(1 | 2) | None)
}

fn with_guard(a: Option<u8>) -> bool {
    matches!(a, Some(b) if b > 1)
}

fn negated(a: Option<u8>, b: bool) -> bool {
    b || !matches!(a, Some(3..)) && !matches!(a, None)
}

fn of_call(a: u8) -> bool {
    a > 0 && matches!(half(a), Some(b) if b > 1)
}

fn calling(a: Option<u8>) -> bool {
    matches!(a, Some(b) if matches!(half(b), Some(_)))
}

fn with_statements(a: Option<u8>) -> bool {
    let mut b = matches!(a, Some(c) if { let d = c + 1; d % 2 == 0 });
    b = matches!(a, Some(c) if b && if c > 1 { half(c * 2) == Some(3) } else { b });
    b
}

fn of_shape(shape: &Shape) -> u8 {
    if matches!(shape, Shape::Circle(_)) {
        1
    } else if matches!(shape, Shape::Rectangle { width, height: Some(height) } if width == height) {
        2
    } else if matches!(shape, Shape::Circle(a) | Shape::Rectangle { width: a, .. } if *a > 2) {
        3
    } else if matches!(shape, Shape::Empty) {
        4
    } else {
        5
    }
}

fn of_color(color: &Color) -> bool {
    matches!(color, Color::Red | Color::Blue)
}

fn in_guard(a: Option<u8>, b: char) -> u8 {
    match a {
        Some(c) if matches!(b, 'a'..='f' | '_') => c,
        Some(c) if matches!(c, 1 | 2) && b == 'z' => c + 10,
        _ => 0,
    }
}

fn in_loop(mut a: Option<u8>) -> u8 {
    let mut turns = 0;
    while matches! { a, Some(1..=9) } {
        turns += 1;
        a = next(a);
    }
    turns
}

fn next(a: Option<u8>) -> Option<u8> {
    if let Some(b) = a { Some(b + 3) } else { None }
}

fn always(a: u8) -> bool {
    matches![a, _,] && matches!(half(a), b if b == Some(2)) || matches!(a, _)
}

pub fn all() {
    for a in vec![None, Some(0), Some(1), Some(2), Some(3), Some(6)] {
        println!("small {}", small(a));
        println!("with_guard {}", with_guard(a));
        println!("negated {} {}", negated(a, true), negated(a, false));
        println!("calling {}", calling(a));
        println!("with_statements {}", with_statements(a));
        println!("in_loop {}", in_loop(a));
        for b in vec!['a', 'z', '_', '-'] {
            println!("in_guard {}", in_guard(a, b));
        }
    }
    for a in 0..5 {
        println!("of_call {}", of_call(a));
        println!("always {}", always(a));
    }
    let shapes = vec![
        Shape::Empty,
        Shape::Circle(1),
        Shape::Rectangle { width: 1, height: None },
        Shape::Rectangle { width: 3, height: Some(1) },
        Shape::Rectangle { width: 1, height: Some(1) },
    ];
    for shape in &shapes {
        println!("of_shape {}", of_shape(shape));
    }
    for color in &vec![Color::Red, Color::Green, Color::Blue] {
        println!("of_color {}", of_color(color));
    }
    println!("matches {} {}", matches(200), matches(1));
}
