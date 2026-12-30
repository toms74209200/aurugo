#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Order {
    name: String,
    price: i32,
}

impl Order {
    fn raise(&mut self, by: i32) -> i32 {
        self.price += by;
        self.price
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(i32),
    Words(Vec<String>),
    End,
}

fn ordered(name: &str, price: i32) -> Order {
    let name = name.to_string();
    Order { name, price }
}

fn add_one(number: &mut i32) {
    *number += 1;
}

fn shown(number: &i32) -> String {
    format!("<{number}>")
}

fn raised(order: &mut Order) -> i32 {
    order.raise(10)
}

fn advance(token: &mut Token) -> bool {
    match token {
        Token::Number(number) if *number > 2 => *token = Token::End,
        Token::Number(number) => *number += 1,
        Token::Words(all) => all.push("more".to_string()),
        Token::End => return false,
    }
    true
}

fn larger<'a>(first: &'a mut i32, second: &'a mut i32) -> &'a mut i32 {
    match first > second {
        true => first,
        false => second,
    }
}

pub fn compared() {
    let (mut a, mut b, c) = (1, 1, 2);
    let same = |x, y| x == y;
    println!("{}", same(&mut a, &mut b));
    let differ = |x, y| x != y;
    println!("{}", differ(&mut a, &c));
    let differ = |x, y| x != y;
    println!("{}", differ(&c, &mut a));
    let less = |x, y| x < y;
    println!("{}", less(&mut a, &mut b));
    let up_to = |x, y| (x <= y, 1);
    println!("{:?}", up_to(&mut a, &mut b));
    let is_one = |x| x == &1;
    println!("{}", is_one(&mut a));
    let is_after = |x| &mut 1 < x;
    println!("{}", is_after(&mut b));
    let is_before = |x| x < &mut 2;
    println!("{}", is_before(&mut b));
}

pub fn compared_values() {
    let (mut first, mut second) = (ordered("a", 1), ordered("a", 1));
    let same = |x, y| x == y;
    println!("{}", same(&mut first, &mut second));
    let (mut first, mut second) = (vec![1.5, 2.5], vec![1.5]);
    let same = |x, y| x == y;
    println!("{}", same(&mut first, &mut second));
    let (mut first, mut second) = ("b".to_string(), "ab".to_string());
    let after = |x, y| x > y;
    println!("{}", after(&mut first, &mut second));
    let (mut first, mut second) = (Token::Number(1), Token::Number(1));
    let same = |x, y| x == y;
    println!("{}", same(&mut first, &mut second));
    let (mut first, mut second) = (Some(1), None);
    let same = |x, y| x == y;
    println!("{}", same(&mut first, &mut second));
    let (mut first, mut second) = ((1, 'a'), (1, 'b'));
    let less = |x, y| x < y;
    println!("{}", less(&mut first, &mut second));
}

pub fn printed() {
    let mut a = 1;
    let show = |x| println!("{x}");
    show(&mut a);
    let show = |x| format!("{x:>4}|{:<3}|{:?}|{0}", x, x);
    println!("{}", show(&mut a));
    let mut half = 0.125;
    let show = |x| format!("{x:.2} {x}");
    println!("{}", show(&mut half));
    let mut text = "text".to_string();
    let show = |x| println!("{x} {x:?}");
    show(&mut text);
    let mut all = ordered("b", 2);
    let show = |x| println!("{x:?}");
    show(&mut all);
}

pub fn passed_on() {
    let mut a = 1;
    let change = |x| {
        let was_one = x == &1;
        add_one(x);
        was_one
    };
    println!("{}", change(&mut a));
    let change = |x| {
        let before = format!("{x}");
        add_one(x);
        before
    };
    println!("{} {a}", change(&mut a));
    let through = |x| x;
    *through(&mut a) += 5;
    let through = |x| x;
    let kept = through(&mut a);
    *kept *= 2;
    println!("{} {}", shown(kept), kept);
    let outer = |x| {
        let inner = |y| x == y;
        inner(&mut 16)
    };
    println!("{}", outer(&mut a));
    let mut all = ordered("c", 3);
    let change = |x| (raised(x), 1);
    println!("{:?} {all:?}", change(&mut all));
    let mut boxed = Box::new(1);
    let through = |x| x;
    add_one(through(&mut boxed));
    let show = |x| println!("{} {x}", &mut 3i32 <= x);
    let through = |x| x;
    show(through(&mut boxed));
    println!("{boxed}");
}

pub fn set_later() {
    let (mut a, mut b) = (1i32, 5);
    let first;
    let second;
    first = &mut a;
    second = &mut b;
    println!("{} {first} {second}", first == second);
    *first += 4;
    println!("{} {}", first == second, first.pow(2));
    let more = larger(first, second);
    *more += 1;
    let mut token = Token::Number(2);
    let place;
    if a > 1 {
        place = &mut token;
    } else {
        return;
    }
    while advance(place) {
        println!("{place:?} {}", place == &Token::End);
    }
    let mut words = Token::Words(Vec::new());
    let held;
    held = &mut words;
    if let Token::Words(all) = held {
        all.push("one".to_string());
    }
    let copy = held.clone();
    advance(held);
    println!("{a} {b} {copy:?} {held:?}");
    let written: &mut i32;
    written = &mut b;
    println!("{written}");
    let mut text = "é".to_string();
    let end: _;
    end = &mut text;
    end.push('!');
    let read = || end.len() + end.to_string().len();
    println!("{} {end}", read());
}

pub fn in_chains() {
    let mut numbers = vec![3, 1, 2];
    let show = |x| println!("{x}");
    numbers.iter_mut().for_each(show);
    let is_large = |x| x > &mut 2;
    println!("{}", numbers.iter_mut().any(is_large));
    let text = |all: String, x| format!("{all}{x},");
    println!("{}", numbers.iter_mut().fold(String::new(), text));
    let numbered = |(at, x)| println!("{at} {x}");
    numbers.iter_mut().enumerate().for_each(numbered);
    let whole = |pair| {
        let (at, x) = pair;
        add_one(x);
        println!("{at}");
    };
    numbers.iter_mut().enumerate().for_each(whole);
    let mut others = vec![4, 5, 3];
    let same = |(x, y)| x == y;
    let found = numbers.iter_mut().zip(others.iter_mut()).map(same);
    println!("{:?}", found.collect::<Vec<bool>>());
    let same = |(at, (x, y))| format!("{at} {}", x == y);
    let found = numbers.iter_mut().zip(others.iter()).enumerate().map(same);
    println!("{:?}", found.collect::<Vec<String>>());
    let through = |x| x;
    numbers.iter_mut().map(through).for_each(|x| *x += 1);
    println!("{numbers:?} {others:?}");
}
