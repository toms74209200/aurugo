pub trait Area {
    fn area(&self) -> i32;
}
pub struct Square(pub i32);
impl Area for Square {
    fn area(&self) -> i32 {
        self.0 * self.0
    }
}
pub struct Strip {
    pub length: i32,
}
impl Area for Strip {
    fn area(&self) -> i32 {
        self.length
    }
}
pub struct Held<T> {
    pub value: T,
}
impl<T> Held<T> {
    fn new(value: T) -> Self {
        Held { value }
    }
    fn instead(self, value: T) -> T {
        value
    }
    fn kept<U>(&self, other: U) -> U {
        other
    }
    fn replaced<U>(&mut self, value: T, other: U) -> U {
        self.value = value;
        other
    }
    fn with<U>(self, other: U) -> (T, U) {
        (self.value, other)
    }
}
pub enum Found<T> {
    One(T),
    Two(T, T),
    Nothing,
}
fn choose<T>(which: bool, first: T, second: T) -> T {
    if which { first } else { second }
}
fn same<T>(value: &T) -> &T {
    value
}
fn optional<T>(value: T) -> Option<T> {
    Some(value)
}
fn pair<T>(first: T, second: T) -> (T, T) {
    (first, second)
}
fn last<T>(values: Vec<T>) -> T {
    let mut values = values;
    values.pop().unwrap()
}
fn boxed<T>(value: T) -> Box<T> {
    Box::new(value)
}
fn made<R>(which: bool, first: R, make: impl Fn() -> R) -> R {
    if which { first } else { make() }
}
fn applied<T, R>(value: T, change: impl Fn(T) -> R) -> R {
    change(value)
}
fn length(text: &str) -> usize {
    text.len()
}

pub fn of_the_issue(c: bool, d: &'static str) -> &'static str {
    let value: &'static str = choose(c, match d { ref x => x }, "b");
    value
}

pub fn numbers<'a>(c: bool, first: &'a i32, second: &'a i32) -> &'a i32 {
    match first {
        ref twice if **twice > 100 => return choose(c, twice, second),
        ref twice => choose(c, twice, choose(!c, second, twice)),
    }
}

pub fn coerced(c: bool, text: &String, inside: &Box<i32>, items: &Vec<i32>) -> String {
    let mut changing = 5;
    let word: &str = choose(c, text, "word");
    let number: &i32 = choose(c, inside, &7);
    let slice: &[i32] = choose(c, items, items.get(0).map(|_| items).unwrap());
    let of_box: &i32 = same(inside);
    let shared: &i32 = choose(c, &mut changing, &9);
    format!("{word} {number} {} {of_box} {shared}", slice.len())
}

pub fn objects(c: bool) -> i32 {
    let by_reference: &dyn Area = choose(c, &Square(3), &Strip { length: 4 });
    let in_box: Box<dyn Area> = choose(c, Box::new(Strip { length: 5 }), Box::new(Square(6)));
    let boxed: Box<dyn Area> = boxed(Square(7));
    by_reference.area() * 10000 + in_box.area() * 100 + boxed.area()
}

pub fn of_types(c: bool, text: &String, number: &i32) -> String {
    let twice = match number { ref twice => twice };
    let made: Held<&str> = Held::new(text);
    let written = Held::<&i32>::new(twice);
    let first: &str = made.instead(text);
    let second: &i32 = written.kept(twice);
    let mut held = Held::new("old");
    let third: &i32 = held.replaced(text, twice);
    let old = held.value;
    let (fourth, fifth): (&str, &i32) = held.with(twice);
    let sixth: &i32 = Held::kept(&written, twice);
    let found: Found<&str> = match c {
        true => Found::One(choose(c, text, "one")),
        false => choose(c, Found::Nothing, Found::Two("two", text)),
    };
    let found = match found {
        Found::One(only) => only.len(),
        Found::Two(first, second) => first.len() * 100 + second.len(),
        Found::Nothing => 0,
    };
    format!("{first} {second} {third} {old} {fourth} {fifth} {sixth} {found}")
}

pub fn inside(c: bool, text: &String, number: &i32) -> String {
    let twice = match number { ref twice => twice };
    let option: Option<&i32> = optional(twice);
    let nested: Option<Option<&str>> = Some(optional(text));
    let result: Result<&i32, &str> = choose(c, Ok(twice), Err(text));
    let failed: Result<i32, &str> = None.ok_or(text);
    let (first, second): (_, &i32) = pair(twice, number);
    let items: Vec<&i32> = vec![choose(c, twice, number), last(vec![twice, number])];
    format!("{option:?} {nested:?} {result:?} {failed:?} {first} {second} {items:?}")
}

pub fn by_closures(c: bool, text: &String, number: &i32) -> String {
    let twice = match number { ref twice => twice };
    let first: &i32 = made(c, twice, || number);
    let second: &i32 = made(c, number, || twice);
    let third: &i32 = applied(twice, |value| value);
    let fourth: &str = applied(1, |_| text);
    let fifth = |value: &str| length(value) + 1;
    let fifth = fifth(choose(c, text, "fifth"));
    format!("{first} {second} {third} {fourth} {fifth}")
}

pub fn of_arguments(c: bool, text: &String, number: &i32) -> String {
    let twice = match number { ref twice => twice };
    let equal = *text == choose(c, "a", "text");
    let (mut word, mut count) = ("before", 1);
    let before = format!("{word} {count}");
    (word, count) = (last(vec![text, text]), 2);
    let mut later = number;
    let sum = *later;
    later = choose(c, twice, number);
    let length = length(choose(c, text, "of"));
    let twice = choose(c, twice, twice);
    format!("{equal} {before} {word} {count} {} {length} {twice}", sum + later)
}

pub fn structs(c: bool, held: &Held<i32>, inside: &Box<Held<i32>>) -> i32 {
    let mut changed = Held::new(5);
    changed.replaced(4, 1);
    let first: &Held<i32> = choose(c, inside, match held { ref twice => twice });
    let second: &Held<i32> = choose(c, &mut changed, held);
    let mut third: Held<&Held<i32>> = Held { value: choose(c, second, inside) };
    third.replaced(inside, 1);
    first.value * 100 + second.value * 10 + third.value.value
}
