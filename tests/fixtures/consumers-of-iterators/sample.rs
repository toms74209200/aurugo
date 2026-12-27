#[derive(Clone, Debug)]
pub struct Tally {
    seen: u32,
    names: String,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Dot,
    Line(u32),
}

pub struct Loud(u32);

impl Loud {
    pub fn new(value: u32) -> Loud {
        Loud(value)
    }
}

impl Clone for Loud {
    fn clone(&self) -> Loud {
        println!("clone {}", self.0);
        Loud(self.0)
    }
}

pub struct Bag {
    items: Vec<u32>,
}

impl Bag {
    pub fn new(items: Vec<u32>) -> Bag {
        Bag { items }
    }

    pub fn count(&self) -> usize {
        println!("count of the bag");
        self.items.iter().count()
    }

    pub fn position(&self, value: u32) -> usize {
        let found = self.items.iter().position(|item| *item == value);
        found.unwrap_or(100)
    }

    pub fn show(&self) {
        self.items.iter().for_each(|item| println!("item {item}"))
    }
}

fn traced(place: &str, value: u32) -> u32 {
    println!("{place} {value}");
    value
}

fn plus(sum: u32, value: &u32) -> u32 {
    println!("plus {sum} {value}");
    sum + value
}

fn is_large(value: &u32) -> bool {
    println!("is_large {value}");
    *value > 2
}

pub fn ends(values: &[u32], text: &str) {
    println!("{} {}", values.iter().count(), text.chars().count());
    println!("{:?} {:?}", values.iter().last(), text.chars().last());
    println!("{}", text.lines().filter(|line| line.len() > 1).count());
    println!("{:?}", text.split(' ').last());
    println!("{}", values.iter().map(|x| traced("map", *x)).count());
    println!("{:?}", values.iter().map(|x| traced("map", *x)).last());
    println!("{:?}", values.iter().skip(1).enumerate().last());
    println!("{}", values.iter().chain(values).take(3).count());
}

pub fn clones(values: &[Loud]) {
    println!("{}", values.iter().cloned().count());
    let last = values.iter().cloned().last();
    println!("{}", last.map(|loud| loud.0).unwrap_or(0));
    println!("{}", values.iter().cloned().any(|loud| loud.0 > 1));
}

pub fn by_number(values: &[u32]) {
    println!("{:?}", values.iter().nth(1).copied());
    println!("{:?}", values.iter().nth(100));
    let mut rest = values.iter().map(|x| traced("nth of", *x));
    println!("{:?} {:?} {:?}", rest.nth(1), rest.nth(0), rest.nth(7));
    let mut ended = values.iter().map_while(|x| match traced("until", *x) {
        2 => None,
        x => Some(x),
    });
    println!("{:?} {:?}", ended.nth(2), ended.next());
    let mut numbered = values.iter().enumerate();
    let mut n = 0;
    let found = numbered.nth({
        n += 1;
        println!("number {n}");
        n
    });
    println!("{found:?} {:?}", numbered.next());
}

pub fn seeking(values: &[u32], names: &[String]) {
    println!("{}", values.iter().any(is_large));
    println!("{}", values.iter().all(is_large));
    println!("{}", values.iter().any(|&x| x > 100));
    println!("{}", values.iter().all(|x| *x > 0));
    println!("{:?}", values.iter().find(|x| traced("find", **x) > 1));
    println!("{:?}", values.iter().copied().find(|&x| x > 100));
    println!("{:?}", names.iter().find(|name| name.len() > 1).cloned());
    println!("{:?}", names.iter().find(|name| name.is_empty()).is_some());
    if let Some(name) = names.iter().find(|name| name.len() > 1) {
        println!("found {name}");
    }
    let doubled = |x: &u32| {
        println!("doubled {x}");
        if *x > 1 { Some(x * 2) } else { None }
    };
    println!("{:?}", values.iter().find_map(doubled));
    println!(
        "{:?}",
        values.iter().position(|x| traced("position", *x) == 3)
    );
    println!("{:?}", values.iter().position(|x| *x == 100));
    let found = values.iter().enumerate().find(|&(i, x)| i > 0 && *x > 1);
    println!("{:?}", found.map(|(i, _)| i));
}

pub fn left(values: &[u32]) {
    let mut held = values.iter();
    println!("{} {:?}", held.any(|x| *x == 1), held.next());
    println!("{:?} {}", held.position(|x| *x == 3), held.by_ref().count());
    println!("{:?} {}", held.next(), held.all(|_| false));
    let mut held = values.iter().map(|x| traced("held", *x));
    println!("{}", held.by_ref().take(2).fold(0, |sum, x| sum + x));
    let lent = &mut held;
    println!("{:?} {:?}", lent.find(|x| *x > 1), lent.last());
    let mut held = values.iter().map(|x| traced("all of", *x));
    println!("{} {:?}", held.all(|x| x != 2), held.next());
    let mut pairs = values.iter().map(|x| traced("left", *x)).zip("abc".chars());
    println!("{:?}", pairs.find(|(x, _)| *x > 1));
    pairs.for_each(|(x, c)| println!("{x} {c}"));
}

pub fn folds(values: &[u32], names: &[String]) {
    println!("{}", values.iter().fold(traced("start", 5), plus));
    let joined = names.iter().fold(String::new(), |mut text, name| {
        if !text.is_empty() {
            text.push(',');
        }
        text.push_str(name);
        text
    });
    println!("{joined}");
    let odd = values.iter().fold(Vec::new(), |mut odd, x| {
        if x % 2 == 1 {
            odd.push(*x);
        }
        odd
    });
    println!("{odd:?}");
    let ends = |(low, high): (u32, u32), x: &u32| {
        (
            if *x < low { *x } else { low },
            if *x > high { *x } else { high },
        )
    };
    let (low, high) = values.iter().fold((100, 0), ends);
    println!("{low} {high}");
    let start = Tally {
        seen: 0,
        names: "names:".to_string(),
    };
    let tally = names.iter().fold(start, |mut tally, name| {
        tally.seen += 1;
        tally.names.push_str(name);
        tally
    });
    println!("{tally:?}");
    let shape = values.iter().fold(Shape::Dot, |shape, x| match shape {
        Shape::Dot => Shape::Line(*x),
        Shape::Line(length) => Shape::Line(length + x),
    });
    println!("{shape:?}");
    let largest = values
        .iter()
        .fold(None, |largest: Option<u32>, x| match largest {
            Some(y) if y > *x => largest,
            _ => Some(*x),
        });
    println!("{largest:?}");
}

pub fn changes(values: &[u32]) {
    let mut total = 0;
    values.iter().for_each(|x| total += x);
    let mut copies = Vec::new();
    values.iter().for_each(|x| copies.push(*x + total));
    match copies.len() {
        0 => values.iter().for_each(|x| println!("none {x}")),
        _ => copies
            .iter()
            .enumerate()
            .for_each(|(i, x)| println!("{i}: {x}")),
    }
    let first = copies.iter().find(|x| **x > 1).copied();
    copies.push(first.unwrap_or(0));
    println!("{copies:?}");
}

pub fn numbers(values: &[f64], small: &[f32], whole: &[u32]) {
    println!(
        "{:?} {:?}",
        values.iter().sum::<f64>(),
        values.iter().copied().product::<f64>()
    );
    println!(
        "{:?} {:?}",
        small.iter().sum::<f32>(),
        small.iter().product::<f32>()
    );
    let empty: f64 = values.iter().filter(|x| **x > 1000.0).sum();
    let one: f32 = small.iter().filter(|x| **x > 1000.0).product();
    println!("{empty:?} {one:?}");
    let zeros: f64 = whole.iter().map(|_| -0.0).sum();
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    println!("{zeros:?} {mean:?}");
    println!("{}", whole.iter().product::<u32>());
    let long: i64 = whole.iter().map(|x| *x as i64 * -1000).product();
    println!("{long}");
}
