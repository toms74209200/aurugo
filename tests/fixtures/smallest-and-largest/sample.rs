#[derive(Clone, Debug)]
pub struct User {
    pub name: String,
    pub age: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Dot,
    Line(u32),
}

fn traced(place: &str, value: u32) -> u32 {
    println!("{place} {value}");
    value
}

fn distance(value: &u32) -> u32 {
    println!("distance {value}");
    if *value > 3 { *value - 3 } else { 3 - *value }
}

fn max(a: u32, b: u32) -> u32 {
    if a > b { a } else { b }
}

pub fn values(numbers: &[u32], signed: &[i64], text: &str, names: &[String]) {
    println!("{:?} {:?}", numbers.iter().min(), numbers.iter().max());
    println!("{:?}", numbers.iter().copied().max().unwrap_or(0).max(4));
    println!("{:?} {:?}", signed.iter().min(), signed.iter().max());
    println!("{:?} {:?}", text.chars().min(), text.chars().max());
    println!("{:?} {:?}", text.bytes().min(), text.bytes().max());
    println!("{:?} {:?}", names.iter().min(), names.iter().max());
    println!("{:?}", text.split(' ').max());
    println!("{:?}", names.iter().map(|name| name.len()).max());
    println!("{}", numbers.iter().max() == Some(&max(4, 2)));
    if let Some(&least) = numbers.iter().filter(|x| **x > 1).min() {
        println!("least {least}");
    }
    match numbers.iter().max() {
        Some(most) if *most > 3 => println!("more than three: {most}"),
        Some(most) => println!("most {most}"),
        None => println!("none"),
    }
}

pub fn keys(numbers: &[u32], signed: &[i64], text: &str, shapes: &[Shape]) {
    println!("{:?}", numbers.iter().copied().max_by_key(distance));
    println!("{:?}", numbers.iter().copied().min_by_key(distance));
    println!("{:?}", numbers.iter().enumerate().max_by_key(|(_, x)| **x));
    println!("{:?}", numbers.iter().enumerate().min_by_key(|&(_, x)| x));
    println!("{:?}", numbers.iter().enumerate().max_by_key(|_| 1));
    println!("{:?}", numbers.iter().enumerate().min_by_key(|_| 1));
    println!("{:?}", signed.iter().max_by_key(|x| x.abs()));
    println!("{:?}", signed.iter().min_by_key(|x| x.abs()));
    println!("{:?}", text.char_indices().max_by_key(|(_, c)| *c));
    println!("{:?}", text.split(' ').max_by_key(|word| word.len()));
    let length = |shape: &Shape| match shape {
        Shape::Dot => 0,
        Shape::Line(length) => *length,
    };
    println!("{:?}", shapes.iter().max_by_key(|shape| length(shape)));
    println!("{:?}", shapes.iter().copied().min_by_key(length));
}

pub fn oldest(users: &[User]) -> Option<&User> {
    users.iter().max_by_key(|user| user.age)
}

pub fn first_name(users: &[User]) -> String {
    let first = users.iter().min_by_key(|user| &user.name);
    first.map(|user| user.name.clone()).unwrap_or(String::new())
}

pub fn moved(users: Vec<User>) -> Option<User> {
    users.into_iter().max_by_key(|user| user.name.clone())
}

pub fn largest_of<T: Ord>(values: &[T]) -> Option<&T> {
    values.iter().max()
}

pub fn least_by<T, K: Ord>(values: &[T], key: impl Fn(&T) -> K) -> Option<&T> {
    values.iter().min_by_key(|value| key(value))
}

pub fn calls(numbers: &[u32]) {
    let made = numbers.iter().map(|x| traced("made", *x));
    println!("{:?}", made.max_by_key(|x| traced("key", x / 2)));
    let kept = numbers.iter().filter(|x| traced("kept", **x) > 1);
    println!("{:?}", kept.min_by_key(|x| traced("key", **x % 3)));
    let mut calls = 0;
    let turning = numbers.iter().max_by_key(|_| {
        calls += 1;
        calls % 3
    });
    println!("{turning:?}");
    println!("{calls}");
}

pub fn borrowed(numbers: &[u32]) {
    let mut rest = numbers.iter().map(|x| traced("rest", *x));
    println!("{:?} {:?}", rest.next(), rest.by_ref().take(2).max());
    println!("{:?}", (&mut rest).min_by_key(|x| traced("key", *x)));
    println!("{:?} {:?}", rest.next(), rest.max());
}

pub fn ends(numbers: &[u32], text: &str) {
    for form in 0..4 {
        let pairs = numbers.iter().map(|x| traced("left", *x));
        let pairs = pairs.zip(text.chars());
        let found = match form {
            0 => pairs.map(|(x, _)| x).min(),
            1 => pairs.map(|(x, _)| x).max(),
            2 => pairs.min_by_key(|(_, c)| *c).map(|(x, _)| x),
            _ => pairs.max_by_key(|(_, c)| *c).map(|(x, _)| x),
        };
        println!("{found:?}");
    }
    let flat = numbers.iter().map(|x| traced("flat", *x));
    let flat = flat.zip(text.chars()).flat_map(|(x, _)| vec![x, x + 1]);
    println!("{:?}", flat.skip(1).max());
    let both = numbers.iter().map(|x| traced("first", *x)).skip(1);
    let both = both.chain(numbers.iter().map(|x| traced("second", *x)));
    println!("{:?}", both.min());
    let until = numbers.iter().map_while(|x| match traced("until", *x) {
        2 => None,
        x => Some(x),
    });
    println!("{:?}", until.max());
}

pub fn nested(rows: &[Vec<u32>]) {
    println!("{:?}", rows.iter().max_by_key(|row| row.len()));
    println!("{:?}", rows.iter().flatten().max());
    println!("{:?}", rows.iter().filter_map(|row| row.iter().min()).max());
    println!("{:?}", rows.iter().map(|row| row.iter().max()).last());
    let widest = rows.iter().min_by_key(|row| row.iter().sum::<u32>());
    let mut widest = widest.cloned().unwrap_or(Vec::new());
    widest.push(1);
    println!("{widest:?} {rows:?}");
}
