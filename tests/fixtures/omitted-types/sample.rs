use std::collections::HashMap;

pub trait Area {
    fn area(&self) -> i32;
}

pub struct Square<T> {
    pub side: T,
}

impl Area for Square<i32> {
    fn area(&self) -> i32 {
        self.side * self.side
    }
}

fn first<T, U>(first: T, _second: U) -> T {
    first
}

pub fn pushed(value: u8) -> Vec<u8> {
    let mut values: Vec<_> = Vec::new();
    values.push(value);
    values
}

pub fn found(key: &str) -> Option<i64> {
    let mut values: HashMap<_, Vec<_>> = HashMap::new();
    values.insert("a".to_string(), vec![40]);
    let found: Option<&Vec<_>> = values.get(key);
    let sum: _ = found?[0] + 2;
    Some(sum)
}

pub fn arguments(value: u8) -> u8 {
    let kept = first::<_, bool>(value, true);
    let mut more = Vec::<_>::new();
    more.push(kept);
    let squares: (Square<_>, _) = (Square { side: 3 }, Square::<_> { side: more[0] });
    let missing = Option::<_>::default();
    let area: u8 = missing.unwrap_or(<Square<_> as Area>::area(&squares.0) as _);
    squares.1.side + area
}

pub fn references(mut value: i16) -> i16 {
    let values = vec![value, 7];
    let slice: &[_] = &values;
    let last: &_ = &slice[1];
    let changed: &mut _ = &mut value;
    *changed += *last;
    value
}

pub fn closures(value: i32) -> i32 {
    let add = |a: _, b: &_| -> _ { a + *b };
    let twice: _ = |a: i32| a * 2;
    let boxed: Box<_> = Box::new(add(value, &1));
    twice(*boxed)
}
