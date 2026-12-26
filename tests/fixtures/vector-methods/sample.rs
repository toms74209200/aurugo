#[derive(Debug, Clone, PartialEq)]
struct Shelf {
    label: String,
    rows: Vec<u8>,
    spare: Vec<u8>,
    least: u8,
    next: Option<Box<Shelf>>,
}

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Dot,
    Line { length: u8 },
    Path(Vec<u8>),
}

#[derive(Debug)]
struct Traced {
    n: usize,
}

impl Clone for Traced {
    fn clone(&self) -> Self {
        println!("clone {}", self.n);
        Traced { n: self.n }
    }
}

impl PartialEq for Traced {
    fn eq(&self, other: &Self) -> bool {
        println!("eq {} {}", self.n, other.n);
        self.n == other.n
    }
}

fn stocked(label: &str, rows: Vec<u8>, next: Option<Box<Shelf>>) -> Shelf {
    Shelf {
        label: label.to_string(),
        rows,
        spare: vec![8, 9],
        least: 2,
        next,
    }
}

fn shapes() -> Vec<Shape> {
    vec![Shape::Dot, Shape::Line { length: 2 }, Shape::Path(vec![1, 2])]
}

fn numbered(count: usize) -> Vec<Traced> {
    let mut values = Vec::with_capacity(4);
    for n in 0..count % 5 {
        values.push(Traced { n });
    }
    values
}

fn seen(value: usize) -> usize {
    println!("seen {value}");
    value
}

fn next(n: &mut usize) -> u8 {
    *n += 1;
    40
}

pub fn inserted(at: usize) {
    let mut names = Vec::new();
    names.insert(0, "b".to_string());
    names.insert(0, "a".to_string());
    names.insert(names.len(), "c".to_string());
    println!("{names:?}");
    let mut values = vec![1u8, 2, 3];
    values.insert(at, 9);
    values.push(4);
    println!("{values:?}");
}

pub fn removed(at: usize) {
    let mut rows = vec![vec![1u8], vec![2], vec![3], vec![4]];
    let mut row = rows.remove(at);
    rows.push(vec![5]);
    row.push(6);
    println!("{row:?} {rows:?}");
    let mut row = rows.swap_remove(at);
    rows.push(vec![7]);
    row.push(8);
    println!("{row:?} {rows:?}");
}

pub fn swap_removed(at: usize) {
    let mut values = vec!["a", "b", "c"];
    println!("{} {values:?}", values.clone().len());
    let value = values.swap_remove(at);
    values.push("d");
    println!("{value} {values:?}");
}

pub fn swapped(at: usize) {
    let mut values = vec![1.5, 2.5, 3.5, 4.5];
    values.swap(0, at);
    println!("{values:?}");
    values.swap(at, 1);
    values.reverse();
    println!("{values:?}");
    values.swap(seen(at), seen(at + 3));
    println!("{values:?}");
}

pub fn truncated(to: usize) {
    let mut rows = vec![vec![1u8], vec![2], vec![3]];
    let before = rows.clone();
    rows.truncate(to);
    println!("{rows:?}");
    rows.push(vec![4]);
    rows.push(vec![5]);
    println!("{before:?} {rows:?} {}", rows.len());
    rows.clear();
    rows.truncate(to);
    rows.push(vec![6]);
    println!("{rows:?} {}", rows.is_empty());
}

pub fn appended(count: usize) {
    let mut first = vec![1usize];
    let mut second = Vec::with_capacity(8);
    second.extend(vec![10, 11, 12, 13]);
    second.truncate(count);
    first.append(&mut second);
    first.push(2);
    second.push(3);
    println!("{first:?} {second:?}");
    second.append(&mut first);
    first.append(&mut vec![4, 5]);
    first.push(6);
    second.push(7);
    println!("{first:?} {second:?}");
    let mut rows = vec![first, second];
    let mut last = vec![count];
    rows[0].append(&mut last);
    last.push(8);
    println!("{rows:?} {last:?}");
    let mut empty = Vec::with_capacity(1);
    empty.append(&mut rows[1]);
    empty.push(1);
    rows[1].push(2);
    println!("{empty:?} {rows:?}");
}

pub fn extended(count: usize) {
    let mut values = vec![1u8];
    let more = vec![2, 3];
    values.extend(&more);
    values.extend(more.iter());
    values.extend(more.iter().map(|value| value + 1).filter(|value| *value > 3));
    values.extend_from_slice(&more);
    values.extend(values.clone());
    values.extend(more);
    println!("{values:?}");
    let mut rows = vec![vec![0u8; count % 5]];
    let mut others = vec![vec![1], vec![2]];
    rows.extend_from_slice(&others);
    rows.extend(others.iter().cloned());
    others[0].push(3);
    rows[1].push(4);
    println!("{rows:?} {others:?}");
    rows.extend(others);
    rows[5].push(5);
    println!("{rows:?}");
    let names = vec!["a".to_string(), "b".to_string()];
    let mut borrowed: Vec<&String> = Vec::new();
    borrowed.extend(&names);
    borrowed.extend(names.iter());
    println!("{borrowed:?}");
}

fn is_even(value: &usize) -> bool {
    value % 2 == 0
}

pub fn retained(least: usize) {
    let mut rows = vec![vec![1usize], vec![2, 3], vec![], vec![4, 5, 6]];
    rows.retain(|row| row.len() >= least);
    rows.push(vec![7]);
    println!("{rows:?}");
    let mut values = vec![1, 2, 3, 4, 5, 6];
    let mut asked = 0;
    values.retain(|value| {
        asked += 1;
        println!("{value}");
        *value % (least + 1) != 1
    });
    println!("{values:?} {asked}");
    values.retain(is_even);
    println!("{values:?}");
    let mut texts = vec!["a", "", "b"];
    texts.retain(|text| !text.is_empty());
    println!("{texts:?}");
}

pub fn retained_until_a_panic(at: usize) {
    let mut values = vec![1usize, 2, 3];
    values.retain(|value| {
        println!("{value}");
        if *value == at {
            panic!("no {value}");
        }
        true
    });
    println!("{values:?}");
}

pub fn combined(count: usize) {
    let names = vec!["a".to_string(), "é".to_string()];
    let texts = vec!["x"; count % 5];
    let separator = String::from(", ");
    println!("[{}] [{}] [{}]", names.join(&separator), texts.join("-"), texts.concat());
    println!("{}", joined(&names, "--"));
    let shown = names.iter().map(|name| name.clone() + "!");
    println!("{}", shown.collect::<Vec<_>>().join(" "));
    let rows = vec![vec![1u8, 2], vec![], vec![3]];
    println!("{:?} {:?} {:?}", rows.concat(), rows.join(&0), rows.join(&rows[0][1]));
    println!("{:?}", separated(&rows, &rows[0]));
    let mut deep = vec![vec![vec![1u8], vec![2]], vec![vec![3]]];
    let mut flat = deep.join(&vec![9]);
    flat[0].push(4);
    deep[0][1].push(5);
    println!("{flat:?} {:?} {deep:?}", deep.concat());
    let copies = vec![numbered(2), numbered(count)];
    println!("{:?}", copies.join(&Traced { n: 7 }));
    println!("{:?}", copies.concat());
    let mixed = vec![shapes(), shapes()];
    println!("{:?} {:?}", mixed.concat(), mixed.join(&Shape::Dot));
    let none: Vec<Vec<u8>> = Vec::new();
    println!("{:?} {:?}", none.concat(), none.join(&1));
}

fn joined(names: &[String], separator: &str) -> String {
    names.join(separator)
}

fn separated(rows: &[Vec<u8>], separator: &[u8]) -> Vec<u8> {
    rows.join(separator)
}

pub fn found(n: usize) {
    let values = numbered(3);
    println!("{}", values.contains(&Traced { n }));
    println!("{}", has(&values, &values[1]));
    println!("{:?} {:?}", values.first(), values.last());
    let shapes = shapes();
    println!("{} {}", shapes.contains(&Shape::Path(vec![1, 2])), shapes.contains(&Shape::Line { length: 3 }));
    println!("{} {}", has(&shapes, &Shape::Dot), shapes.contains(&shapes[2]));
    let numbers = vec![f64::NAN, -0.0];
    println!("{} {} {}", numbers.contains(&f64::NAN), numbers.contains(&0.0), has(&numbers, &0.0));
    let texts = vec!["a", "b"];
    println!("{} {}", texts.contains(&"b"), texts.contains(&"c"));
    let none: Vec<usize> = Vec::with_capacity(seen(2));
    println!("{:?} {:?} {}", none.first(), none.last(), none.contains(&n));
}

fn has<T: PartialEq>(values: &[T], sought: &T) -> bool {
    values.contains(sought)
}

pub fn copied(count: usize) {
    let shelves = vec![stocked("a", vec![1], None), stocked("b", vec![2], None)];
    let mut copies = shelves.to_vec();
    copies[0].rows.push(3);
    copies.reverse();
    println!("{:?} {:?} {}", copies[1].rows, shelves[0].rows, copies == shelves);
    println!("{:?}", copies_of(&numbered(count)));
    let mut rows = vec![vec![1u8], vec![2]];
    rows.insert(0, rows[1].clone());
    rows[0].push(3);
    rows[2].push(4);
    println!("{rows:?}");
}

fn copies_of<T: Clone>(values: &[T]) -> Vec<T> {
    let mut copies = values.to_vec();
    copies.extend_from_slice(values);
    copies
}

fn change(shelf: &mut Shelf, at: usize) {
    let least = shelf.least;
    shelf.rows.insert(at, least);
    shelf.rows.retain(|value| *value >= shelf.least);
    shelf.rows.append(&mut shelf.spare);
    shelf.spare.push(1);
    shelf.rows.swap(0, at);
    shelf.rows.extend(&shelf.spare);
    if let Some(next) = &mut shelf.next {
        change(next, at);
        next.rows.truncate(3);
        shelf.rows.extend_from_slice(&next.rows);
    }
}

pub fn in_fields(at: usize) {
    let inner = stocked("inner", vec![5, 6, 1], None);
    let mut outer = stocked("outer", vec![1, 3, 4], Some(Box::new(inner)));
    change(&mut outer, at);
    println!("{outer:?}");
}

fn change_shape(shape: &mut Shape, at: usize) {
    if let Shape::Path(steps) = shape {
        steps.insert(at, 7);
        println!("{}", steps.remove(0));
        steps.append(&mut vec![8]);
        steps.reverse();
        steps.retain(|step| *step != 2);
    }
}

pub fn in_other_places(at: usize) {
    let mut maybe = Some(vec![1, 2, 3]);
    if let Some(values) = &mut maybe {
        values.truncate(at);
        values.insert(0, 5);
        println!("{:?} {:?}", values.first(), values.last());
    }
    println!("{maybe:?}");
    let mut shapes = shapes();
    change_shape(&mut shapes[2], at);
    println!("{shapes:?}");
    let mut taken = vec![at as u8];
    if let Shape::Path(steps) = &mut shapes[2] {
        taken.append(steps);
    }
    println!("{taken:?} {shapes:?}");
    let mut boxed = Box::new(vec![1, 2, 3]);
    boxed.insert(at, 9);
    boxed.swap(0, 1);
    boxed.extend(vec![4]);
    println!("{}", boxed.swap_remove(at));
    println!("{boxed:?}");
    let mut pair = (vec![1, 2], vec![3]);
    pair.0.append(&mut pair.1);
    pair.1.push(4);
    println!("{pair:?}");
    println!("{}", pair.0.remove(at));
}

pub fn in_order_of_row(row: usize) {
    let mut rows = vec![vec![1usize, 2, 3], vec![4]];
    rows[seen(row)].insert(seen(1), seen(9));
    println!("{rows:?}");
}

pub fn in_order_of_element(at: usize) {
    let mut rows = vec![vec![1usize, 2, 3], vec![4]];
    rows[seen(0)].insert(seen(at), seen(9));
    println!("{} {}", rows[seen(0)].remove(seen(at)), rows[0].swap_remove(seen(at)));
    println!("{rows:?}");
}

pub fn in_order_of_arguments(at: usize) {
    let mut n = at;
    let mut values = vec![1u8, 2, 3];
    println!("{:?}", (values[0], values.remove(0), values[0], values.len()));
    println!("{:?}", (values.contains(&3), values.pop(), values.contains(&3)));
    values.insert(n, next(&mut n));
    println!("{values:?} {n}");
    values.swap(seen(n), seen(at + 9));
}

#[derive(Debug, Clone, Copy)]
struct Mark;

#[derive(Debug)]
enum Only {
    Way(Mark, ()),
}

#[derive(Debug)]
enum Never {}

#[derive(Debug)]
struct Marks<T> {
    marks: (Mark, Only),
    more: T,
}

fn holding<T>(capacity: usize, value: T) -> Vec<T> {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values
}

fn held<T>(capacity: usize, value: T) -> Vec<T> {
    holding(capacity, value)
}

fn perhaps<T>(capacity: usize, value: Option<T>) -> Vec<Option<T>> {
    let mut values = Vec::with_capacity(capacity);
    values.push(value);
    values
}

fn within<T>(capacity: usize, more: T) -> Vec<Marks<T>> {
    let mut values = Vec::with_capacity(capacity);
    let marks = (Mark, Only::Way(Mark, ()));
    values.push(Marks { marks, more });
    values
}

pub fn reserved_without_a_size(capacity: usize) {
    let mut marks = Vec::with_capacity(seen(capacity));
    marks.push(Mark);
    marks.append(&mut holding(usize::MAX, Mark));
    let mut units = Vec::with_capacity(usize::MAX);
    units.push(());
    let mut ways = Vec::with_capacity(capacity);
    ways.push((Only::Way(Mark, ()), Marks { marks: (Mark, Only::Way(Mark, ())), more: () }));
    let mut results: Vec<Result<Mark, Never>> = Vec::with_capacity(capacity);
    results.push(Ok(Mark));
    let never: Vec<Option<Never>> = Vec::with_capacity(capacity);
    println!("{marks:?} {units:?} {ways:?} {results:?} {}", never.len());
    println!("{:?} {:?}", holding(capacity, ()), holding(capacity, (Mark, ())));
    println!("{:?}", held(capacity, Mark));
}

pub fn reserved_for_a_parameter(capacity: usize) {
    println!("{:?} {:?}", within(1, 2), within(capacity % 5, "a"));
    println!("{:?} {:?}", perhaps(capacity % 5, Some(1u8)), perhaps(1, Some(())));
    println!("{:?} {:?}", held(capacity % 5, &2u8), holding(1, Some(())));
    if capacity == 4 {
        println!("{:?}", held(usize::MAX, &2u8));
    }
    println!("{:?}", holding(capacity, 1u8));
    if capacity == 9 {
        println!("{:?}", holding(usize::MAX / 8, 1u64));
    }
}

pub fn reserved_with_a_size(capacity: usize) {
    let mut values: Vec<(Mark, u8)> = Vec::with_capacity(capacity);
    values.push((Mark, 1));
    println!("{values:?}");
}

pub fn reserved_by_a_constant(at: usize) {
    if at > 3 {
        println!("{:?}", Vec::<u8>::with_capacity(usize::MAX));
    }
    println!("{:?}", Vec::<Option<Mark>>::with_capacity(at));
}
