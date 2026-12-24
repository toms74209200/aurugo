enum Shape {
    Empty,
    Circle(u8),
    Rectangle { width: u8, name: String },
}

fn half(a: u8) -> Option<u8> {
    println!("half {a}");
    if a % 2 == 0 { Some(a / 2) } else { None }
}

fn returned(a: Option<u8>) -> u8 {
    let Some(b) = a else { return 0 };
    b + 1
}

fn of_call(a: u8) -> Option<u8> {
    let Some(b) = half(a) else {
        println!("odd {a}");
        return None;
    };
    let Some(b): Option<u8> = half(b) else {
        return Some(b);
    };
    Some(b)
}

fn of_result(a: Result<u8, String>) -> String {
    let Err(message) = a else {
        return "fine".to_string();
    };
    message
}

fn ends(a: Option<u8>) {
    let None = a else {
        println!("some");
        return;
    };
    println!("none");
}

fn of_shape(shape: &Shape) -> u8 {
    let Shape::Rectangle { width, name } = shape else {
        let (Shape::Circle(width) | Shape::Rectangle { width, .. }) = shape else {
            return 0;
        };
        return *width;
    };
    println!("{name}");
    *width + 100
}

fn of_tuple(a: Option<u8>, b: u8) -> u8 {
    let (Some(c), mut d) = (a, b + 1) else {
        return b;
    };
    d += c;
    d
}

fn nested(a: Option<Option<u8>>) -> u8 {
    let Some(Some(b @ (1 | 2))) = a else {
        if let Some(None) = a {
            return 10;
        } else {
            return 20;
        }
    };
    b
}

fn in_loop(numbers: &[Option<u8>]) -> u8 {
    let mut sum = 0;
    'numbers: for number in numbers {
        let Some(number) = number else { continue };
        let 1.. = *number else { break };
        loop {
            let Some(rest) = half(sum) else {
                sum += number;
                continue 'numbers;
            };
            let 0..5 = rest else { break 'numbers };
            sum += 3;
        }
    }
    sum
}

fn unused(a: Option<u8>) -> u8 {
    let Some(_) = a else { return 1 };
    let Some(mut b) = a else { return 2 };
    b = 3;
    let c = a else { return 4 };
    let (d, _) = (c, 1) else { return 5 };
    returned(d)
}

fn panics(a: Option<u8>) -> u8 {
    let Some(b) = a else { panic!("nothing") };
    b
}

pub fn all() {
    for a in vec![None, Some(0), Some(1), Some(2), Some(3)] {
        println!("returned {}", returned(a));
        ends(a);
        println!("of_tuple {}", of_tuple(a, 6));
        println!("nested {}", nested(Some(a)));
        println!("unused {}", unused(a));
    }
    println!("nested {}", nested(None));
    for a in 0..6 {
        println!("of_call {}", returned(of_call(a)));
    }
    println!("of_result {}", of_result(Ok(1)));
    println!("of_result {}", of_result(Err("bad".to_string())));
    let rectangle = Shape::Rectangle { width: 2, name: "name".to_string() };
    for shape in &vec![Shape::Empty, Shape::Circle(3), rectangle] {
        println!("of_shape {}", of_shape(shape));
    }
    println!("in_loop {}", in_loop(&vec![Some(1), None, Some(2), Some(4), Some(9)]));
    println!("in_loop {}", in_loop(&vec![Some(1), Some(0), Some(4)]));
    println!("panics {}", panics(Some(1)));
}
