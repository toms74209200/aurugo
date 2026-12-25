#[derive(Clone)]
struct Inner {
    bytes: Vec<u8>,
}

#[derive(Clone)]
struct Outer {
    bytes: Vec<u8>,
    inner: Inner,
}

fn made(byte: u8) -> Outer {
    let inner = Inner { bytes: vec![byte, byte] };
    Outer { bytes: vec![byte], inner }
}

pub fn cloned_structs() {
    let mut values = vec![made(1), made(2)];
    let mut cloned: Vec<Outer> = values.iter().cloned().map(|value| value).collect();
    cloned[0].bytes[0] = 10;
    cloned[1].inner.bytes[0] = 20;
    println!("{} {}", values[0].bytes[0], values[1].inner.bytes[0]);
    values[0].bytes[0] = 5;
    values[0].inner.bytes.push(6);
    println!("{} {}", cloned[0].bytes[0], cloned[0].inner.bytes.len());
}

pub fn parts_of_structs() {
    let values = vec![made(1), made(2)];
    let mut own: Vec<Vec<u8>> = values.iter().map(|value| value.bytes.clone()).collect();
    own[0][0] = 77;
    own[1].push(1);
    let mut inner: Vec<Vec<u8>> = values.iter().map(|value| &value.inner.bytes).cloned().collect();
    inner[0][0] = 78;
    let mut moved: Vec<Vec<u8>> = values.iter().cloned().map(|value| value.inner.bytes).collect();
    moved[0][0] = 79;
    let mut kept: Vec<Outer> = values
        .iter()
        .map(|value| value.clone())
        .filter(|value| value.bytes[0] > 0)
        .collect();
    kept[1].inner.bytes[0] = 80;
    println!("{} {}", values[0].bytes[0], values[1].bytes.len());
    println!("{} {}", values[0].inner.bytes[0], values[1].inner.bytes[0]);
    println!("{} {} {} {}", own[0][0], inner[0][0], moved[0][0], kept[1].inner.bytes[0]);
}

pub fn single_values() {
    let values = vec![made(1), made(2)];
    let mut first = values.iter().cloned().next().unwrap();
    first.bytes[0] = 81;
    let mut again = values.iter().next().unwrap().clone();
    again.bytes[0] = 82;
    for mut value in values.iter().cloned() {
        value.bytes[0] = 83;
    }
    for mut value in values.iter().cloned().filter(|value| value.bytes.len() > 0) {
        value.inner.bytes[0] = 84;
    }
    println!("{} {} {}", values[0].bytes[0], first.bytes[0], again.bytes[0]);
    println!("{} {}", values[1].bytes[0], values[1].inner.bytes[0]);
}

struct Counted {
    count: i32,
}

impl Clone for Counted {
    fn clone(&self) -> Counted {
        println!("clone {}", self.count);
        Counted { count: self.count + 100 }
    }
}

pub fn clones_by_hand() {
    let values = vec![Counted { count: 1 }, Counted { count: 2 }, Counted { count: 3 }];
    let mut cloned = values.iter().cloned();
    println!("made");
    println!("{}", cloned.next().unwrap().count);
    println!("{}", cloned.map(|value| value.count).sum::<i32>());
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
}

pub fn copied_structs() {
    let points = vec![Point { x: 1 }, Point { x: 2 }];
    let mut copied: Vec<Point> = points.iter().copied().collect();
    copied[0].x = 7;
    for mut point in points.iter().copied() {
        point.x += 1;
        println!("{}", point.x);
    }
    let mut dereferenced: Vec<Point> = points.iter().map(|point| *point).collect();
    dereferenced[0].x = 9;
    println!("{} {} {}", points[0].x, copied[0].x, dereferenced[0].x);
}

#[derive(Clone)]
enum Shape {
    Bytes(Vec<u8>),
    Nothing,
}

pub fn cloned_enums() {
    let shapes = vec![Shape::Bytes(vec![1]), Shape::Nothing];
    let mut cloned: Vec<Shape> = shapes.iter().cloned().collect();
    if let Shape::Bytes(bytes) = &mut cloned[0] {
        bytes[0] = 5;
    }
    let first = |shape: &Shape| match shape {
        Shape::Bytes(bytes) => bytes[0],
        Shape::Nothing => 10,
    };
    println!("{} {}", shapes.iter().map(first).sum::<u8>(), cloned.iter().map(first).sum::<u8>());
}

pub fn boxes() {
    let boxes = vec![Box::new(1), Box::new(2)];
    let mut cloned: Vec<Box<i32>> = boxes.iter().cloned().collect();
    *cloned[0] = 4;
    println!("{} {}", *boxes[0], boxes.iter().map(|number| **number).sum::<i32>());
    let boxed = Box::new(vec![1, 2]);
    println!("{}", boxed.iter().sum::<i32>());
    let moved: Vec<i32> = boxed.into_iter().collect();
    println!("{}", moved.len());
}

pub fn changed_afterwards() {
    let mut numbers = vec![1, 2, 3];
    let kept: Vec<i32> = numbers.iter().copied().collect();
    let sum: i32 = numbers.iter().sum();
    numbers[0] = 100;
    numbers.push(4);
    println!("{} {} {}", kept[0], kept.len(), sum);
    let changed: Vec<Vec<i32>> = vec![kept]
        .into_iter()
        .map(|mut numbers| {
            numbers[0] = 3;
            numbers
        })
        .collect();
    println!("{} {}", changed[0][0], numbers[0]);
    numbers = numbers.into_iter().map(|number| number + 1).collect();
    println!("{} {}", numbers[0], numbers.len());
}

pub fn cloned_tuples() {
    let pairs = vec![(vec![1], 2)];
    let mut cloned: Vec<(Vec<i32>, i32)> = pairs.iter().cloned().collect();
    cloned[0].0[0] = 9;
    cloned[0].1 = 4;
    println!("{} {}", pairs[0].0[0], pairs[0].1);
    println!("{} {}", cloned[0].0[0], cloned[0].1);
}
