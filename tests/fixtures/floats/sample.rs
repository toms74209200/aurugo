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

fn bits(name: &str, a: f64) {
    let is_nan = a != a;
    println!("{name} {is_nan} {} {}", a == 0.0 && 1.0 / a < 0.0, a < 0.0);
    let mut rest = if a < 0.0 { -a } else { a };
    let mut exponent = 0;
    if is_nan || rest == 0.0 || rest == 1.0 / 0.0 {
        println!("{}", is_nan || rest > 1.0);
        return;
    }
    while rest >= 1.0 {
        rest /= 2.0;
        exponent += 1;
    }
    while rest < 0.5 {
        rest *= 2.0;
        exponent -= 1;
    }
    let mut digits = 0u64;
    for _ in 0..53 {
        rest *= 2.0;
        digits *= 2;
        if rest >= 1.0 {
            rest -= 1.0;
            digits += 1;
        }
    }
    println!("{digits} {exponent}");
}

fn single_bits(name: &str, a: f32) {
    let is_nan = a != a;
    println!("{name} {is_nan} {} {}", a == 0.0 && 1.0 / a < 0.0, a < 0.0);
    let mut rest = if a < 0.0 { -a } else { a };
    let mut exponent = 0;
    if is_nan || rest == 0.0 || rest == 1.0 / 0.0 {
        println!("{}", is_nan || rest > 1.0);
        return;
    }
    while rest >= 1.0 {
        rest /= 2.0;
        exponent += 1;
    }
    while rest < 0.5 {
        rest *= 2.0;
        exponent -= 1;
    }
    let mut digits = 0u32;
    for _ in 0..24 {
        rest *= 2.0;
        digits *= 2;
        if rest >= 1.0 {
            rest -= 1.0;
            digits += 1;
        }
    }
    println!("{digits} {exponent}");
}

fn special() -> Vec<f64> {
    let zero = 0.0;
    vec![
        zero, -zero, 1.0 / zero, -1.0 / zero, zero / zero, 1.0, -1.5, 0.1, 0.7, -3.25, 1e308,
        -1.7976931348623157e308, 5e-324, 2.2250738585072014e-308, 1e16, 9007199254740993.0,
        0.3333333333333333,
    ]
}

fn special_singles() -> Vec<f32> {
    let zero = 0.0;
    vec![
        zero, -zero, 1.0 / zero, -1.0 / zero, zero / zero, 1.0, -1.5, 0.1, 0.7, -3.25, 3.4e38,
        1e-45, 1.1754944e-38, 16777216.0, 0.33333334,
    ]
}

fn fused(a: f64, b: f64, c: f64) -> f64 {
    let product = a * b;
    product + c
}

fn mixed(a: f64, b: f64, c: f64) -> f64 {
    a - -b * (c + a) / b - (a - (b - c)) % 7.5 + a / (b * c)
}

fn mixed_singles(a: f32, b: f32, c: f32) -> f32 {
    a - -b * (c + a) / b - (a - (b - c)) % 7.5 + a / (b * c)
}

pub fn arithmetic() {
    let all = special();
    for a in &all {
        for b in &all {
            bits("add", a + b);
            bits("subtract", *a - *b);
            bits("multiply", a * *b);
            bits("divide", *a / b);
            bits("remainder", a % b);
            bits("mixed", mixed(*a, *b, 0.7));
            println!("{} {} {}", a == b, a < b, a >= b);
        }
        bits("negative", -a);
        bits("fused", fused(*a, *a, -0.01));
        bits("less", 0.5 - -a);
    }
    println!("{}", all == special());
}

pub fn arithmetic_of_singles() {
    let all = special_singles();
    for a in &all {
        for b in &all {
            single_bits("add", a + b);
            single_bits("subtract", *a - *b);
            single_bits("multiply", a * *b);
            single_bits("divide", *a / b);
            single_bits("remainder", a % b);
            single_bits("mixed", mixed_singles(*a, *b, 0.7));
        }
        single_bits("sum", a + 0.1 + 0.2 + 0.3);
        single_bits("negative", -a);
    }
}

pub fn constants() {
    bits("tenths", 0.1 + 0.2);
    bits("more tenths", 0.1 + 0.2 + 0.3 - 0.6);
    bits("nested", 0.7 * (0.1 + 0.2));
    bits("infinity", 1.0 / 0.0);
    bits("below", -1.0 / 0.0);
    bits("nan", 0.0 / 0.0);
    bits("zero", -0.0);
    bits("no zero", 0.0 + -0.0);
    bits("overflow", 1e308 * 10.0);
    bits("remainder", 5.5 % -2.0);
    bits("no remainder", -5.5 % 0.0);
    bits("steps", 1.0 - 0.9 - 0.1);
    single_bits("tenths", 0.1 + 0.2);
    single_bits("steps", 16777216.0 + 1.0 + 1.0);
    single_bits("overflow", 3.4e38 * 10.0);
    single_bits("remainder", 5.3 % 0.1);
    single_bits("zero", -0.0);
}

pub fn assignments() {
    let mut a = 0.1;
    a += 0.2;
    a -= 1.5;
    a *= a;
    a /= 3.0;
    bits("double", a);
    a %= 0.1;
    a += -a * 2.0;
    bits("double", a);
    let mut b = 0.1f32;
    b += 0.2;
    b -= 1.5;
    b *= b;
    b /= 3.0;
    single_bits("single", b);
    b %= 0.1;
    single_bits("single", b);
    let mut point = Point { x: 1.0, y: 2.0 };
    point.x /= 3.0;
    point.y /= 3.0;
    let mut values = vec![point, point];
    values[1].x *= 3.0;
    values[1].y += values[0].y;
    bits("field", values[1].x);
    single_bits("field", values[1].y);
    let mut sum = 0.0;
    for step in vec![0.1, 0.2, 0.3] {
        sum += step * step;
    }
    bits("sum", sum);
}

fn class(a: f64) -> u8 {
    match a {
        0.0 => 0,
        1.5 | -1.5 | 2f64 => 1,
        ..-100.0 => 2,
        -1e2..=-1. => 3,
        0.1..0.3 | 0.5..=0.7 => 4,
        1e300.. => 5,
        _ => 6,
    }
}

fn class_of_single(a: &f32) -> u8 {
    match a {
        -0.0 | 0.1 | 0.100000001 => 1,
        0.7 => 2,
        ..=0.0 => 3,
        x if *x > 1.0 => 4,
        _ => 5,
    }
}

fn tiny(a: f64) -> u8 {
    match a {
        -1e-46 => 1,
        1e-46 => 2,
        -1e-50..=1e-50 => 3,
        -1e-400 => 4,
        1.00000005960464477538 => 5,
        3.4028235677973366e38 | 1e39 => 6,
        -1e-45..=1.0 => 7,
        _ => 8,
    }
}

fn tiny_single(a: f32) -> u8 {
    match a {
        -1e-46 => 1,
        1e-45 | -1e-45 => 2,
        1.00000005960464477538 => 3,
        1.00000005960464477540 => 4,
        3.40282356e38 => 5,
        -7e-46..=1.0 => 6,
        _ => 7,
    }
}

fn asked() -> bool {
    println!("asked");
    false
}

fn is_beside(a: f64) -> bool {
    match a {
        ..1.0 | 1.0..2.0 if asked() => true,
        _ => false,
    }
}

fn size(point: &Point) -> u8 {
    match point {
        Point { x: 0.0, y: 0.0 } => 0,
        Point { x: 0.0..=1.0, .. } => 1,
        Point { y, .. } if *y < 0.0 => 2,
        _ => 3,
    }
}

pub fn patterns() {
    for a in special() {
        println!("{} {}", class(a), class(-a));
        let end = match Some(a) {
            Some(1.0 | 0.1) => 1,
            Some(0.0..) => 2,
            Some(_) => 3,
            None => 4,
        };
        println!("{end}");
    }
    for a in literals() {
        println!("{}", class(a));
    }
    for a in &special_singles() {
        println!("{}", class_of_single(a));
        println!("{}", size(&Point { x: 0.5, y: *a }) + size(&Point { x: -0.0, y: *a }));
        println!("{}", size(&Point { x: 1.5, y: *a }));
    }
    println!("{}", match 0.1 + 0.2 { 0.3 => 1, 0.30000000000000004 => 2, _ => 3 });
    println!("{}", match 1.5f32 { 1.5 => 1, _ => 2 });
    let near: Vec<f64> = vec![
        1e-46, 1e-50, 1e-51, 1e-45, 5e-324, 0.0, 1.00000005960464477539, 1.0, 1.0000001,
        3.4028235677973366e38, 1e39, 1.7976931348623157e308,
    ];
    for a in near {
        println!("{} {}", tiny(a), tiny(-a));
        println!("{} {}", tiny_single(a as f32), tiny_single(-a as f32));
    }
    for a in vec![0.5, 1.0, 1.5, 2.0] {
        println!("{}", is_beside(a));
    }
    println!("{} {}", 1e-46f32 == 0.0, 1e-46 == 0.0);
    println!("{} {}", 1.0 / -1e-46f32, 1.0 / -1e-46);
}

fn to_integers(a: f64) {
    println!("{} {} {}", a as i8, a as i16, a as i32);
    println!("{} {}", a as i64, a as isize);
    println!("{} {} {}", a as u8, a as u16, a as u32);
    println!("{} {}", a as u64, a as usize);
}

fn single_to_integers(a: f32) {
    println!("{} {} {}", a as i8, a as i16, a as i32);
    println!("{} {}", a as i64, a as isize);
    println!("{} {} {}", a as u8, a as u16, a as u32);
    println!("{} {}", a as u64, a as usize);
}

fn from_integers(a: u64) {
    bits("u64", a as f64);
    bits("i64", a as i64 as f64);
    bits("u32", a as u32 as f64);
    bits("i8", a as i8 as f64);
    single_bits("u64", a as f32);
    single_bits("i64", a as i64 as f32);
    single_bits("usize", a as usize as f32);
    single_bits("i32", a as i32 as f32);
    single_bits("u16", a as u16 as f32);
}

pub fn casts() {
    for a in special() {
        to_integers(a);
        single_bits("f32", a as f32);
        bits("f64", a as f64);
        bits("back", a as f32 as f64);
    }
    for a in vec![
        127.9, 128.0, 255.9, 256.0, 2147483646.9, 2147483647.5, 2147483648.0, 4294967295.9,
        9223372036854774784.0, 9223372036854775808.0, 18446744073709549568.0,
        18446744073709551616.0, 0.9,
    ] {
        to_integers(a);
        to_integers(-a);
        single_to_integers(a as f32);
        single_to_integers(-a as f32);
    }
    for a in special_singles() {
        single_to_integers(a);
        bits("f64", a as f64);
        single_bits("f32", a as f32);
    }
    let numbers: Vec<u64> = vec![
        0,
        1,
        16777217,
        9007199254740993,
        9007199791611905,
        9223371761976868863,
        18446743523953737727,
        18446744073709551615,
    ];
    for a in numbers {
        from_integers(a);
    }
    bits("literal", 1 as f64);
    bits("large", 9007199254740993i64 as f64);
    bits("complement", !0u8 as f64);
    single_bits("literal", 0.1 as f32);
    single_bits("negative", -1 as f32);
    single_bits("rounded twice", 1.00000017881393432617187499f64 as f32);
    single_bits("rounded once", 1.00000017881393432617187499);
    single_bits("infinite", 1e300f64 as f32);
    bits("f32", 0.1f32 as f64);
    bits("f32 of literal", 1 as f32 as f64);
    println!("{} {} {}", 1.9 as i32, -1.9 as u8, 1e10 as i32);
    println!("{} {}", 300.7f32 as u8, (0.1 + 0.2) as i8);
    println!("{}", (0.0 / 0.0) as i64);
    println!("{}", 97.5 as u8 as char);
}

fn shown(a: f64) {
    println!("{a}");
    println!("{} {a:.2} {a:.0} {a:.20}", a.to_string());
    println!("[{a:8.3}] [{a:<8.1}] [{a:^9.1}] [{a:*^9.1}] [{a:>9}]");
    println!("[{a:08.2}] [{a:08}] [{a:*>08.2}] [{a:<012}] [{a:值>6}]");
    let width = 7;
    let single = a as f32;
    println!("[{a:width$}] [{a:0width$.1}] [{:1$.2}]", a, width);
    println!("{single} {single:.3} [{single:9.1}] [{single:09}]");
}

pub fn texts() {
    for a in special() {
        shown(a);
        shown(-a);
    }
    for a in literals() {
        shown(a);
    }
    for a in &singles() {
        println!("{a} {:.1} {}", a, a.to_string());
    }
    for a in vec![0.125, 0.375, 2.5, 3.5, 1e21, 1e-7, 123456.789, 0.05, 1.005, 99.995, 313797.625] {
        shown(a);
    }
    println!("{} {} {}", 1.0, 0.1 + 0.2, 0.1f32 + 0.2);
    println!("{} {} {}", 313797.625f32, -175812.125f32, 313797.375f32);
    println!("{} {:.1}", 1e15, 0.25f32);
    println!("{}", 1.5.to_string() + &(-0.0f32).to_string());
    print!("{:.3}", 2.0 / 3.0);
    println!("{}", format!("{:.1}{}", 0.05, 7f32));
}

pub fn precisions() {
    let text = "値é12".to_string();
    println!("[{text:.3}] [{text:.0}] [{text:.9}] [{:5.1}]", "ab");
    println!("[{text:>6.2}] [{text:*^6.2}] [{text:06.2}] [{text:<6.2}]");
    println!("{:.2}", "one two");
    println!("[{:.2}] [{:5.2}] [{:05.0}]", 1234, 7u8, -7);
    println!("{}", format!("{text:.2}") + "%");
}
