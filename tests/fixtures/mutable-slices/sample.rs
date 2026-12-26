#[derive(Debug, Clone, PartialEq)]
struct Shelf {
    items: Vec<i32>,
    rows: Vec<Vec<i32>>,
    boxed: Box<Vec<i32>>,
    next: Option<Box<Shelf>>,
}

#[derive(Debug, Clone, PartialEq)]
struct Label {
    text: String,
    count: u8,
}

#[derive(Debug, PartialEq)]
struct Numbered(u8);

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Empty,
    Row(Vec<i32>),
    Dot { x: i32 },
}

trait Order {
    fn arrange(&self, values: &mut [i32]);
    fn arrange_rest(&self, values: &mut [i32]) {
        self.arrange(&mut values[1..]);
    }
}

struct Ascending;
struct Scaled(i32);

impl Clone for Numbered {
    fn clone(&self) -> Self {
        Numbered(self.0 + 100)
    }
}

impl Label {
    fn grow(&mut self) {
        self.text.push('+');
        self.count += 1;
    }
}

impl Order for Ascending {
    fn arrange(&self, values: &mut [i32]) {
        quicksort(values);
    }
}

impl Order for Scaled {
    fn arrange(&self, values: &mut [i32]) {
        for at in 0..values.len() {
            values[at] *= self.0;
        }
    }
}

impl Shelf {
    fn sort(&mut self) {
        quicksort(&mut self.items);
    }

    fn sort_row(&mut self, at: usize) {
        quicksort(&mut self.rows[at]);
    }

    fn all(&mut self) -> &mut [i32] {
        &mut self.items
    }

    fn part(&mut self, start: usize, end: usize) -> &mut [i32] {
        &mut self.items[start..end]
    }
}

fn spare() -> Vec<i32> {
    let mut values = Vec::with_capacity(9);
    values.extend(vec![5, 3, 8, 1, 9, 2]);
    values.truncate(5);
    values.pop();
    values
}

fn stocked(next: Option<Box<Shelf>>) -> Shelf {
    Shelf {
        items: spare(),
        rows: vec![vec![2, 1], spare(), vec![]],
        boxed: Box::new(spare()),
        next,
    }
}

fn seen(value: usize) -> usize {
    println!("seen {value}");
    value
}

fn borrowed(values: &mut Vec<i32>) -> &mut Vec<i32> {
    println!("borrowed {values:?}");
    values
}

fn quicksort(values: &mut [i32]) {
    if values.len() < 2 {
        return;
    }
    let middle = partition(values);
    quicksort(&mut values[..middle]);
    quicksort(&mut values[middle + 1..]);
}

fn partition(values: &mut [i32]) -> usize {
    let last = values.len() - 1;
    let pivot = values[last];
    let mut at = 0;
    for next in 0..last {
        if values[next] < pivot {
            values.swap(next, at);
            at += 1;
        }
    }
    values.swap(at, last);
    at
}

fn merge(values: &mut [i32], middle: usize) {
    let (left, right) = (values[..middle].to_vec(), values[middle..].to_vec());
    let (mut first, mut second) = (0, 0);
    for at in 0..values.len() {
        let is_left = second == right.len() || first < left.len() && left[first] <= right[second];
        if is_left {
            values[at] = left[first];
            first += 1;
        } else {
            values[at] = right[second];
            second += 1;
        }
    }
}

fn merge_sort(values: &mut [i32]) {
    let middle = values.len() / 2;
    if middle > 0 {
        merge_sort(&mut values[..middle]);
        merge_sort(&mut values[middle..]);
        merge(values, middle);
    }
}

fn bump(values: &mut [i32]) -> i32 {
    values[0] += 10;
    values[0]
}

fn set(values: &mut [i32], value: i32) {
    values[0] = value;
}

fn same(values: &mut Vec<i32>) -> &mut [i32] {
    values
}

fn from<'a>(values: &'a mut [i32], at: usize) -> &'a mut [i32] {
    match at {
        0 => values,
        _ => from(&mut values[1..], at - 1),
    }
}

fn longer<'a>(first: &'a mut Vec<i32>, second: &'a mut Vec<i32>) -> &'a mut [i32] {
    if first.len() > second.len() {
        return first;
    }
    second
}

fn fill<T: Clone>(values: &mut [T], value: &T) {
    for at in 0..values.len() {
        values[at] = value.clone();
    }
}

fn largest_first<T: PartialOrd>(values: &mut [T]) {
    let mut largest = 0;
    for at in 0..values.len() {
        if values[at] > values[largest] {
            largest = at;
        }
    }
    values.swap(0, largest);
}

fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn with(change: impl Fn(&mut [i32]), values: &mut Vec<i32>, start: usize) {
    change(values);
    println!("{values:?}");
    change(&mut values[start..]);
}

fn on_vector(change: impl Fn(&mut Vec<i32>), values: &mut Vec<i32>) {
    change(values);
    values.push(4);
    change(values);
}

pub fn sorted(start: usize, end: usize) {
    let mut values = spare();
    quicksort(&mut values[start..end]);
    println!("{values:?}");
    quicksort(&mut values);
    println!("{values:?}");
    values.reverse();
    merge_sort(&mut values[start..=end]);
    println!("{values:?}");
    merge_sort(&mut values);
    println!("{values:?}");
}

pub fn converted(start: usize, end: usize) {
    let mut shelf = stocked(None);
    let before = shelf.clone();
    shelf.sort();
    println!("{shelf:?}");
    set(&mut shelf.boxed, 60);
    set(&mut *shelf.boxed, shelf.items[0] + 61);
    println!("{:?}", shelf.boxed);
    let values = &mut shelf.items;
    println!("{} {}", bump(values), bump(&mut *values));
    let boxed = &mut shelf.boxed;
    println!("{} {}", bump(boxed), bump(&mut **boxed));
    println!("{shelf:?}");
    shelf.all()[start] = 70;
    println!("{shelf:?}");
    shelf.part(start, end)[0] = 71;
    println!("{shelf:?}");
    shelf.sort_row(end);
    println!("{shelf:?} {before:?}");
}

pub fn with_a_type(start: usize, end: usize) {
    let (mut one, mut two) = (spare(), vec![7]);
    let values: &mut [i32] = &mut one;
    values[start] = 1;
    println!("{values:?}");
    let values: &mut [i32] = if start > end { &mut one } else { &mut two };
    values[0] = 2;
    println!("{one:?} {two:?}");
    let values: &mut [i32] = match start {
        0 => borrowed(&mut one),
        1 => &mut two,
        _ => &mut one[end..],
    };
    values.reverse();
    println!("{one:?} {two:?}");
    let mut values = &mut one[..];
    values[0] = 3;
    if start == end {
        values = &mut two;
    }
    values[0] = 4;
    println!("{one:?} {two:?}");
}

pub fn owners_after_changes_of_length(start: usize, end: usize) {
    let mut values = spare();
    same(&mut values)[start] = 1;
    values.push(6);
    let rest = &mut values[end..];
    rest[0] = 2;
    println!("{values:?}");
    values.push(7);
    set(&mut values, 8);
    println!("{values:?}");
    let vector = &mut values;
    set(vector, 9);
    vector.truncate(start);
    vector.push(10);
    set(vector, 11);
    println!("{vector:?}");
    *vector = vec![12, 13];
    set(vector, 14);
    println!("{values:?}");
}

pub fn borrowed_again(start: usize, end: usize) {
    let mut values = spare();
    let whole = &mut values[..];
    set(whole, 20);
    println!("{}", whole[start]);
    let part = &mut whole[start..];
    part[0] = 21;
    let again = &mut *part;
    set(again, 22 + again[0]);
    let inner = &mut again[..end][..1];
    inner[0] += 1;
    println!("{} {}", total(inner), total(&part[..1]));
    println!("{} {:?}", total(&*whole), &whole[..]);
    whole.swap(start, end);
    println!("{values:?}");
    from(&mut values, start)[0] = 23;
    println!("{values:?}");
}

pub fn shorter_each_time(start: usize, end: usize) {
    let mut values = spare();
    let mut rest = &mut values[start..];
    let mut sum = 0;
    while rest.len() > 1 {
        rest[1] += rest[0];
        sum += rest[0];
        rest = &mut rest[1..];
        if sum > end as i32 {
            break;
        }
    }
    rest[0] = sum;
    println!("{values:?}");
}

pub fn elements(start: usize, end: usize) {
    let mut labels = vec![
        Label {
            text: "é".to_string(),
            count: 1,
        },
        Label {
            text: "b".to_string(),
            count: 2,
        },
        Label {
            text: "c".to_string(),
            count: 254,
        },
    ];
    let before = labels.clone();
    let part = &mut labels[..];
    part[start].grow();
    part[end].count += 1;
    part[start].text.push_str("!");
    let label = &mut part[end];
    label.grow();
    let copy = part[0].clone();
    part[1] = copy;
    part[0].count = 9;
    println!("{labels:?} {before:?}");
    let mut rows = vec![vec![1], vec![2, 3], vec![]];
    let part: &mut [Vec<i32>] = &mut rows;
    part[start].push(4);
    set(&mut part[end], 5);
    part[1] = vec![6];
    println!("{rows:?}");
}

pub fn kinds_of_elements(start: usize, end: usize) {
    let mut shapes = vec![Shape::Empty, Shape::Row(vec![1, 2]), Shape::Dot { x: 3 }];
    let before = shapes.clone();
    let part = &mut shapes[..];
    if let Shape::Row(values) = &mut part[start] {
        set(values, 4);
        values.push(5);
        set(&mut values[1..], 6);
    }
    match &mut part[end] {
        Shape::Dot { x } => *x += 1,
        Shape::Row(values) => values.reverse(),
        Shape::Empty => part[end] = Shape::Dot { x: 7 },
    }
    part.swap(start, end);
    println!("{shapes:?} {before:?}");
    let mut options = vec![Some("a".to_string()), None, Some("c".to_string())];
    let part = &mut options[..];
    if let Some(text) = &mut part[start] {
        text.push('d');
    }
    part[end] = None;
    println!("{options:?}");
    let mut texts = vec!["a", "b", "c"];
    let part: &mut [&str] = &mut texts;
    part[start] = part[end];
    println!("{texts:?} {}", texts.contains(&"b"));
    let mut floats = vec![0.0, -0.0, 1.5];
    let part = &mut floats[..];
    part[start] = -part[end];
    part[end] /= 0.0;
    println!("{floats:?}");
}

pub fn without_size(start: usize, end: usize) {
    let mut units = vec![(); 3];
    let part = &mut units[start..];
    part[0] = ();
    part.reverse();
    part.swap(0, end);
    println!("{} {:?}", part.len(), part);
    fill(&mut units[..end], &());
    println!("{units:?}");
}

pub fn read(start: usize, end: usize) {
    let mut values = spare();
    let other = values.clone();
    let part = &mut values[start..];
    println!("{} {}", part.len(), part.is_empty());
    println!("{:?} {:?} {:?}", part.first(), part.last(), part.get(end));
    println!("{} {}", part.contains(&8), part == &other[start..]);
    println!("{} {}", part[..] == other, *part == other[end..]);
    println!(
        "{part:?} {:?}",
        part.iter().map(|value| value * 2).collect::<Vec<i32>>()
    );
    let kept = part.to_vec();
    part[0] = 30;
    let mut sum = 0;
    for value in part.iter() {
        sum += value;
    }
    for value in &*part {
        sum += *value;
    }
    println!("{sum} {kept:?} {values:?}");
}

pub fn clones(start: usize, end: usize) {
    let mut numbers = vec![Numbered(1), Numbered(2), Numbered(3)];
    let part = &mut numbers[start..];
    let copy = part.to_vec();
    let first = part[0].clone();
    part[end] = first.clone();
    println!("{copy:?} {first:?} {numbers:?}");
    fill(&mut numbers[..end], &first);
    println!("{numbers:?}");
    let mut rows = vec![vec![1], vec![2], vec![3]];
    let row = rows[0].clone();
    fill(&mut rows[start..], &row);
    rows[2].push(4);
    rows[1][0] = 5;
    println!("{rows:?} {row:?}");
}

pub fn generic(start: usize, end: usize) {
    let mut texts = vec!["b".to_string(), "é".to_string(), "a".to_string()];
    largest_first(&mut texts[start..end]);
    println!("{texts:?}");
    largest_first::<String>(&mut texts);
    println!("{texts:?}");
    let mut floats = vec![1.5, f64::NAN, 2.5];
    largest_first(&mut floats[start..]);
    println!("{floats:?}");
    let mut known_later = Vec::new();
    known_later.push(Default::default());
    largest_first(&mut known_later);
    fill(&mut known_later, &7u8);
    println!("{known_later:?}");
}

pub fn by_traits(start: usize, end: usize) {
    let mut values = spare();
    let orders: Vec<Box<dyn Order>> = vec![Box::new(Scaled(-2)), Box::new(Ascending)];
    for order in &orders {
        order.arrange(&mut values);
        println!("{values:?}");
        order.arrange_rest(&mut values[start..end]);
        println!("{values:?}");
    }
}

pub fn in_closures(start: usize, end: usize) {
    let mut values = spare();
    with(quicksort, &mut values, start);
    println!("{values:?}");
    with(|part| part[end] = 40, &mut values, start);
    println!("{values:?}");
    on_vector(|vector| quicksort(vector), &mut values);
    println!("{values:?}");
    let mut sum = 0;
    let mut change = |part: &mut [i32], by: i32| {
        part[0] += by;
        sum += part[0];
    };
    change(&mut values, 1);
    change(&mut values[start..], 2);
    println!("{sum} {values:?}");
    let part = &mut values[start..];
    let mut take = |at: usize| {
        let taken = part[at];
        part[at] = 0;
        taken
    };
    println!("{:?}", (take(0), take(0), take(end)));
    println!("{values:?}");
    let part = &mut values[..end];
    let mut next = move || bump(part);
    println!("{} {}", next(), next());
    println!("{values:?}");
}

pub fn in_order(start: usize, end: usize) {
    let mut values = spare();
    set(&mut values[seen(start)..seen(end)], seen(3) as i32);
    println!("{values:?}");
    set(borrowed(&mut values), seen(4) as i32);
    println!("{values:?}");
    let mut rows = vec![spare(), vec![1]];
    set(&mut rows[seen(start)][seen(end)..], seen(5) as i32);
    println!("{rows:?}");
    set(&mut rows[start], seen(6) as i32);
    println!("{rows:?}");
    set(&mut values[start..], seen(7) as i32);
    set(&mut values[..][..end], seen(8) as i32);
    println!("{values:?}");
    set(&mut values[start..], values_of(seen(end))[seen(start)]);
    println!("{values:?}");
}

fn values_of(length: usize) -> Vec<i32> {
    vec![length as i32; length % 8]
}

pub fn copies_before_changes(start: usize, end: usize) {
    let mut values = spare();
    let part = &mut values[..];
    println!("{:?}", (part[start], bump(part), part[start]));
    println!("{}", part[end] + bump(part) * part[start]);
    let pair = (part[start], {
        part[start] = 50;
        part[end]
    });
    println!("{pair:?}");
    part[end] += bump(part);
    part[start] = bump(part) - part[start];
    println!("{part:?}");
    let ended = (part[start], {
        values[start] = 51;
        values[end]
    });
    println!("{ended:?} {values:?}");
}

pub fn in_patterns(start: usize, end: usize) {
    let mut values = spare();
    let ref mut whole = values[..];
    whole[start] = 52;
    let ref mut part = values[start..];
    part[0] += 1;
    println!("{values:?}");
    let mut at = start;
    match values[at..] {
        ref mut part => {
            at = end;
            part[at] = 53;
        }
    }
    println!("{at} {values:?}");
    match values[..] {
        ref mut part if part.len() == end => part.reverse(),
        ref mut part => part[end] = 54,
    }
    println!("{values:?}");
}

pub fn inside_others(start: usize, end: usize) {
    let mut shelf = stocked(Some(Box::new(stocked(None))));
    if let Some(next) = &mut shelf.next {
        set(&mut next.items[start..], 55);
        next.items.push(56);
        next.sort_row(end);
        set(next.part(0, end), 57);
    }
    println!("{shelf:?}");
    let mut shelves = vec![shelf.clone(), shelf];
    let part = &mut shelves[..];
    set(&mut part[start].items, 58);
    part[1].rows[end][0] = 59;
    println!("{shelves:?}");
}

pub fn chosen(start: usize, end: usize) {
    let (mut first, mut second) = (vec![1; start % 8], vec![2; end % 8]);
    longer(&mut first, &mut second)[0] = 3;
    println!("{first:?} {second:?}");
}

pub fn temporary(start: usize, end: usize) {
    println!("{}", bump(&mut spare()[start..end]));
    println!("{}", bump(&mut vec![61, 62]));
    let part = &mut spare()[..end];
    part[start] = 63;
    println!("{part:?}");
}
