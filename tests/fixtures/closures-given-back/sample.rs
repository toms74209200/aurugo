use std::collections::HashMap;

struct Held<T> {
    value: T,
    count: u8,
}
impl<T> Held<T> {
    fn give<F: Fn() -> u8>(&self, read: F) -> F {
        read
    }
    fn count_and_give<F: Fn() -> u8>(&mut self, read: F) -> F {
        self.count += 1;
        read
    }
    fn of<F: Fn() -> u8>(read: F) -> F {
        read
    }
    fn lend(&self) -> &T {
        &self.value
    }
    fn with(&self, read: impl Fn(&T) -> u8, more: u8) -> u8 {
        read(&self.value) + more
    }
}
struct Named<'a> {
    text: &'a str,
}

fn same<F: Fn() -> u8>(read: F) -> F {
    read
}
fn same_with<F: Fn(u8) -> u8>(read: F) -> F {
    read
}
fn same_test<F: Fn(char) -> bool>(test: F) -> F {
    test
}
fn same_change<F: FnMut()>(step: F) -> F {
    step
}
fn first<F: Fn() -> u8, G: FnMut()>(read: F, mut step: G) -> F {
    step();
    read
}
fn whole<T>(value: T) -> T {
    value
}
fn lent<F: Fn() -> u8>(read: &F) -> &F {
    read
}
fn in_option<F: Fn() -> u8>(read: &F) -> Option<&F> {
    Some(read)
}
fn in_tuple<F: Fn() -> u8>(read: &F) -> (u8, &F) {
    (1, read)
}
fn in_vec<F: Fn() -> u8>(read: &F) -> Vec<&F> {
    vec![read, read]
}
fn in_struct<F: Fn() -> u8>(read: &F) -> Held<&F> {
    Held {
        value: read,
        count: 1,
    }
}
fn in_box<F: Fn() -> u8>(read: &F) -> Box<&F> {
    Box::new(read)
}
fn in_map<F: Fn() -> u8>(read: &F) -> HashMap<u8, &F> {
    let mut reads = HashMap::new();
    reads.insert(1, read);
    reads
}
fn put<'a, F: Fn() -> u8>(place: &mut &'a F, read: &'a F) {
    *place = read;
}
fn called<F: Fn() -> u8>(read: F, more: u8) -> u8 {
    read() + more
}
fn called_behind<F: Fn() -> u8>(read: &F) -> u8 {
    read()
}
fn added<'a, F: Fn() -> u8>(sum: (&'a F, u8), value: &u8) -> (&'a F, u8) {
    (sum.0, sum.1 + (sum.0)() + value)
}

fn by_functions<'a>(mut a: &'a u8, b: &'a u8) -> Vec<u8> {
    let read = same(|| *a + 1);
    let twice = same(same(|| *a + 2));
    let mut held = Held { value: 1, count: 2 };
    let by_method = held.give(|| *a + 3);
    let by_changing_method = held.count_and_give(|| *a + 4);
    let of_type = Held::<u8>::of(|| *a + 5);
    a = b;
    let read_all = read() + twice() + by_method() + by_changing_method() + of_type();
    vec![read_all, held.count, *a]
}
fn by_other_names<'a>(mut a: &'a u8, b: &'a u8, is_first: bool) -> Vec<u8> {
    let read = same(|| *a + 1);
    let of_branch = if is_first { same(&read) } else { &read };
    let of_loop = loop {
        break lent(&read);
    };
    let mut of_place = &read;
    put(&mut of_place, whole(&read));
    let by_another = same(|| read() + 1);
    let later;
    later = same(move || by_another() + 1);
    a = b;
    vec![of_branch(), of_loop(), of_place(), later(), *a]
}
fn inside_other_values<'a>(mut a: &'a u8, b: &'a u8) -> Vec<u8> {
    let read = || *a + 1;
    let option = in_option(&read);
    let tuple = in_tuple(&read);
    let list = in_vec(&read);
    let held = in_struct(&read);
    let boxed = in_box(&read);
    let map = in_map(&read);
    let of_option = || option.unwrap()();
    let of_tuple = || (tuple.1)() + tuple.0;
    let of_list = || list[1]();
    let of_struct = || held.lend()() + held.count;
    let of_box = || called_behind(*boxed);
    let of_map = || map[&1]();
    let of_all = list.iter().map(|read| read());
    let mut left = list.iter();
    let mut of_next = || left.next().unwrap()();
    let mut pairs = list.iter().zip(&list);
    let mut of_pair = || {
        let (_, read) = pairs.next().unwrap();
        read()
    };
    a = b;
    let sum: u8 = of_all.sum();
    let read_all = vec![
        of_option(),
        of_tuple(),
        of_list(),
        of_struct(),
        of_box(),
        of_map(),
        of_next(),
        of_pair(),
    ];
    read_all.into_iter().chain(vec![sum, *a]).collect()
}
fn in_unfinished_expressions<'a>(mut a: &'a u8, b: &'a u8, c: &'a u8) -> Vec<u8> {
    let start = a;
    let as_argument = called(same(|| *a + 1), {
        a = b;
        1
    });
    a = start;
    let as_callee = same_with(|more| *a + more)({
        a = b;
        2
    });
    a = start;
    let read = || *a + 1;
    let behind_receiver = Held {
        value: &read,
        count: 1,
    }
    .with(|read| read(), {
        a = b;
        3
    });
    let read = || *a + 1;
    let (_, in_fold) = vec![1, 2].iter().fold((&read, 0), {
        a = c;
        added
    });
    a = start;
    let replaced = "abc".replace(same_test(|c| c.len_utf8() == *a as usize), {
        a = b;
        "de"
    });
    vec![
        as_argument,
        as_callee,
        behind_receiver,
        in_fold,
        replaced.len() as u8,
        *a,
    ]
}
fn in_loops<'a>(mut a: &'a u8, b: &'a u8, list: &[u8]) -> Vec<u8> {
    let before = same(|| *a + 1);
    let mut sum = 0;
    for value in list {
        let inside = same(|| *a + *value);
        a = b;
        sum += before() + inside();
    }
    let more = list.iter().map(|value| same_with(|more| *a + more)(*value));
    vec![sum, more.sum()]
}
fn of_other_places<'a>(mut text: &'a str, mut list: &'a [u8], named: &mut Named<'a>) -> Vec<usize> {
    let mut pair = (text, 1);
    let mut maybe = Some(text);
    let of_text = same(|| text.len() as u8);
    let of_list = same(|| list.len() as u8);
    let of_field = same(|| named.text.len() as u8);
    let of_pair = same(|| pair.0.len() as u8);
    let of_option = same(move || maybe.unwrap_or("").len() as u8);
    text = "ab";
    list = &list[1..];
    named.text = "abc";
    pair.0 = "abcd";
    maybe = None;
    let read = vec![of_text(), of_list(), of_field(), of_pair(), of_option()];
    let read = read.into_iter().map(|length| length as usize);
    let now = vec![text.len(), list.len(), named.text.len(), pair.0.len()];
    read.chain(now)
        .chain(vec![maybe.unwrap_or("abcde").len()])
        .collect()
}
fn not_the_same<'a>(a: &'a mut u8, mut b: &'a mut u8, c: &'a mut u8, d: &u8) -> u8 {
    let read = first(|| *d + 1, || *b += 1);
    b = c;
    *b += read();
    let mut step = same_change(|| *a += 1);
    step();
    step();
    let left = *b;
    let a = b;
    *a += 1;
    left
}

pub fn run() {
    println!("{:?}", by_functions(&1, &10));
    println!("{:?}", by_other_names(&1, &10, true));
    println!("{:?}", by_other_names(&1, &10, false));
    println!("{:?}", inside_other_values(&1, &10));
    println!("{:?}", in_unfinished_expressions(&1, &10, &20));
    println!("{:?}", in_loops(&1, &10, &vec![1, 2]));
    let mut named = Named { text: "a" };
    println!("{:?}", of_other_places("a", &vec![1, 2, 3], &mut named));
    let (mut a, mut b, mut c) = (1, 2, 3);
    println!("{}", not_the_same(&mut a, &mut b, &mut c, &4));
    println!("{a} {b} {c}");
}
