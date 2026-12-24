#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    x: f64,
    y: f32,
}

#[derive(Clone, PartialEq)]
struct Path {
    points: Vec<Point>,
    end: Option<f64>,
}

fn literals() -> Vec<f64> {
    vec![
        1.0, 1., 0.5, 1e3, 1E-3, 1_000.2_5, 1.5e+3, 1f64, 1.0_f64, 007.5, 0.1, 1e-400, 5e-324,
        1.7976931348623157e308, 123456789012345678901234567890123456789012.0,
        0.1000000000000000055511151231257827021181583404541015625,
    ]
}

fn singles() -> Vec<f32> {
    vec![
        1.0, 2.5f32, 1f32, 0.1, 16777217.0, 3.4028235e38, 1e-45, 1e-46, 7e-46, 0.3_f32,
        340282346638528859811704183484516925440f32,
    ]
}

fn orders(a: f64, b: f64) {
    println!("{} {} {}", a == b, a != b, a < b);
    println!("{} {} {}", a <= b, a > b, a >= b);
}

fn largest<T: PartialOrd + Copy>(values: &[T], first: T) -> T {
    let mut largest = first;
    for value in values {
        if *value > largest {
            largest = *value;
        }
    }
    largest
}

fn negated(a: f32) -> f32 {
    -a
}

pub fn comparisons() {
    let all = literals();
    for a in &all {
        for b in &all {
            orders(*a, *b);
            orders(-*a, *b);
        }
    }
    let all = singles();
    for a in &all {
        for b in &all {
            println!("{} {}", a == b, -*a < *b);
        }
    }
    println!("{} {}", 0.1 == 0.1000000000000000055, 0.1 == 0.10000000000000002);
    println!("{} {}", 0.1f32 == 0.100000001, 0.1 < 0.10000001f32);
    println!("{} {}", 0.0 == -0.0, 0.0 > -0.0);
    println!("{}", largest(&literals(), 0.0) == 1.7976931348623157e308);
    println!("{}", largest(&singles(), 1.5) > 1e38);
    println!("{}", negated(1.5) == -1.5);
    println!("{}", --1.5 == -(-(1.5)));
}

pub fn fields() {
    let point = Point { x: 0.1, y: 0.1 };
    let other = Point { x: 0.1, ..point };
    println!("{} {}", point == other, point.x == 0.1);
    println!("{} {}", point.y == 0.1, point.y < 0.2);
    println!("{}", Point { x: -0.0, y: 0.0 } == Point { x: 0.0, y: -0.0 });
    let path = Path {
        points: vec![point, other],
        end: Some(1.5),
    };
    let mut copy = path.clone();
    println!("{}", copy == path);
    copy.points[1].x = -0.1;
    println!("{} {}", copy == path, path.points[1].x == 0.1);
    copy.end = None;
    println!("{}", copy.end == Some(1.5));
    let mut values = vec![1.5, 2.5];
    values.push(3.5f32);
    println!("{} {}", values == vec![1.5, 2.5, 3.5], values.len());
}
