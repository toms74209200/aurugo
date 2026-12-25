pub trait Named<'a> {
    fn name(&self) -> &'a str;
}

#[derive(Clone)]
pub struct Tag<'a> {
    pub text: &'a str,
}

impl<'a> Named<'a> for Tag<'a> {
    fn name(&self) -> &'a str {
        self.text
    }
}

pub struct Shelf<T> {
    pub items: Vec<T>,
}

impl<T: Clone> Shelf<T> {
    pub fn with<U: Clone>(&self, other: U, count: &impl Clone) -> (Vec<T>, U, usize) {
        let counts = vec![count.clone(); 2];
        (self.items.clone(), other.clone(), counts.len())
    }

    pub fn of<U>(items: Vec<T>, _seen: U, change: impl Fn(U) -> T, seen: U) -> Shelf<T> {
        let mut items = items;
        items.push(change(seen));
        Shelf { items }
    }
}

pub fn labelled<'a, T>(value: T, by: impl Named<'a>) -> (T, &'a str) {
    (value, by.name())
}

pub fn first_of<T: Clone, U>(value: &T, other: U, more: impl Clone, by: &impl Named<'static>) -> (T, U, usize) {
    let more = vec![more; 3];
    (value.clone(), other, more.len() + by.name().len())
}

pub fn none_of<T>(_ignored: impl Clone) -> Option<T> {
    None
}

pub fn times<T>(value: T, count: u8, change: impl Fn(T) -> T, tag: impl Clone) -> T {
    if count == 0 {
        value
    } else {
        times::<T>(change(value), count - 1, change, tag)
    }
}

pub fn called(call: impl Fn(u8, Tag<'static>) -> (u8, &'static str)) -> (u8, &'static str) {
    call(7, Tag { text: "called" })
}

pub fn unnamed<'a: 'a>(by: impl Named<'a>) -> &'a str {
    by.name()
}

pub fn sums() -> Vec<u64> {
    let tag = Tag { text: "tag" };
    let (large, name) = labelled::<u64>(5_000_000_000, tag.clone());
    let (small, _) = labelled::<u8>(200, Tag { text: "" });
    let (given, _) = labelled::<Option<i64>>(None, tag.clone());
    let (kept, more, count) = first_of::<Vec<u8>, i16>(&vec![1, 2], -3, None::<u8>, &tag);
    let (_, _, constants) = first_of::<Alone, f64>(&Alone, 1.0, 5, &tag);
    let missing = none_of::<u32>(1.5);
    vec![
        large + 1,
        name.len() as u64,
        small as u64,
        given.unwrap_or(-1) as u64,
        kept.len() as u64,
        (more + 4) as u64,
        count as u64,
        constants as u64,
        missing.unwrap_or(4_000_000_000) as u64,
        times::<u64>(3, 4, |value| value * 100, "tag") + 1,
    ]
}

#[derive(Clone)]
struct Alone;

pub fn on_a_shelf() -> (usize, u64) {
    let shelf = Shelf { items: vec!["a".to_string()] };
    let (items, other, count) = shelf.with::<u64>(5_000_000_000, &'c');
    let (_, texts, _) = Shelf::with::<Vec<&str>>(&shelf, vec!["b"], &vec![1u8]);
    let longer = Shelf::<String>::of::<u8>(items, 1, |seen| seen.to_string(), 255);
    (longer.items[1].len() + texts.len() + count, other)
}

pub fn by_name() -> (u8, &'static str) {
    let (number, text) = called(labelled::<u8>);
    (number + 1, unnamed::<'static>(Tag { text }))
}
