use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct Shelf {
    items: Vec<u8>,
    rows: Vec<Vec<u8>>,
    names: Vec<String>,
    label: String,
    next: Option<Box<Shelf>>,
}

struct Cuts<'a> {
    items: &'a [u8],
    text: &'a str,
}

const TEXT: &str = "aé€😀\u{301}";

fn stocked(next: Option<Box<Shelf>>) -> Shelf {
    Shelf {
        items: spare(),
        rows: rows(),
        names: vec!["né".to_string(), "m".to_string(), "é€".to_string()],
        label: TEXT.to_string(),
        next,
    }
}

fn spare() -> Vec<u8> {
    let mut values = Vec::with_capacity(8);
    values.extend(vec![10, 11, 12, 13, 14, 15]);
    values.truncate(4);
    values.pop();
    values
}

fn rows() -> Vec<Vec<u8>> {
    let mut rows = Vec::with_capacity(8);
    rows.push(vec![1, 2, 3]);
    rows.push(spare());
    rows.push(vec![]);
    rows.push(vec![4]);
    rows
}

fn seen(value: usize) -> usize {
    println!("seen {value}");
    value
}

fn row_of(rows: &[Vec<u8>], at: usize) -> &[u8] {
    println!("row {at}");
    &rows[at]
}

fn borrowed(rows: &mut Vec<Vec<u8>>) -> &mut Vec<Vec<u8>> {
    println!("rows");
    rows
}

fn both(part: &[u8], later: usize) -> usize {
    part.len() * 10 + later
}

fn both_of_text(part: &str, later: usize) -> usize {
    part.len() * 10 + later
}

fn grown(values: &mut Vec<u8>) -> usize {
    values.push(1);
    values.len()
}

fn first_of<T: Clone>(values: &[T], end: usize) -> Vec<T> {
    values[..end].to_vec()
}

fn rest_after(values: &[u8], start: usize) -> Option<&[u8]> {
    if start < 9 {
        Some(&values[start..])
    } else {
        None
    }
}

fn halves(text: &str, at: usize) -> (&str, &str) {
    (&text[..at], &text[at..])
}

impl Shelf {
    fn head(&self, end: usize) -> &[u8] {
        &self.items[..end]
    }

    fn tail(&self, start: usize) -> &str {
        &self.label[start..]
    }

    fn turned(&mut self, start: usize, end: usize) {
        self.items[start..end].reverse();
        self.rows[..][1][start..].reverse();
    }
}

pub fn leading(values: &[u8], end: usize) -> &[u8] {
    &values[..end]
}

pub fn whole(start: usize, _: usize) {
    let values = spare();
    let part = &values[..];
    let text = TEXT.to_string();
    println!(
        "{part:?} {:?} {:?} {}",
        &part[..],
        &text[..],
        &text[..][..] == text
    );
    println!("{}", part[start]);
}

pub fn from(start: usize, _: usize) {
    let values = spare();
    println!("{:?}", &values[start..]);
    let all = Vec::with_capacity(8);
    let mut all: Vec<usize> = all;
    all.push(start);
    println!("{:?}", &all[1..]);
}

pub fn to(_: usize, end: usize) {
    let values = spare();
    println!("{:?}", &values[..end]);
}

pub fn through(_: usize, last: usize) {
    let values = spare();
    println!("{:?}", &values[..=last]);
}

pub fn between(start: usize, end: usize) {
    let values = spare();
    println!("{:?}", &values[start..end]);
}

pub fn between_through(start: usize, last: usize) {
    let values = spare();
    println!("{:?}", &values[start..=last]);
}

pub fn of_slice(start: usize, end: usize) {
    let values = spare();
    let part = &values[1..];
    println!("{:?} {:?}", &part[start..], &part[start..end]);
    println!("{:?}", &part[start..=end]);
}

pub fn text_from(start: usize, _: usize) {
    println!("{}", &TEXT[start..]);
}

pub fn text_to(_: usize, end: usize) {
    let text = TEXT.to_string();
    println!("{}", &text[..end]);
}

pub fn text_through(_: usize, last: usize) {
    println!("{}", &TEXT[..=last]);
}

pub fn text_between(start: usize, end: usize) {
    let text = TEXT.to_string();
    println!("{}", &text[start..end]);
}

pub fn text_between_through(start: usize, last: usize) {
    println!("{}", &TEXT[start..=last]);
}

pub fn text_of_quotes(start: usize, last: usize) {
    let text = "\"'\\\n";
    println!("{:?} {:?}", &text[start..], &text[..=last]);
}

pub fn text_of_controls(start: usize, end: usize) {
    let text = "\u{85}\u{200b}\u{e000}\u{10ffff}";
    println!("{:?}", &text[start..end]);
}

pub fn nested(start: usize, end: usize) {
    let values = spare();
    println!("{:?}", &values[1..][1..][..1]);
    println!("{:?}", &values[start..][..end]);
    println!("{}", &TEXT[start..][..=end]);
}

pub fn of_types_without_size(start: usize, end: usize) {
    let values = vec![(), (), ()];
    println!("{} {}", values[start..].len(), values[start..=end].len());
}

pub fn from_the_largest(start: usize, _: usize) {
    let values = spare();
    if start == 0 {
        println!("{:?}", &values[usize::MAX..]);
    }
    if start == 1 {
        println!("{:?}", &values[..usize::MAX]);
    }
    if start == 2 {
        println!("{:?}", &values[..=usize::MAX]);
    }
    if start == 3 {
        println!("{:?}", &TEXT[usize::MAX..]);
    }
    if start == 4 {
        println!("{:?}", &TEXT[..=usize::MAX]);
    }
    if start == 5 {
        println!("{:?}", &values[4_294_967_296..]);
    }
    if start == 6 {
        println!("{:?}", &values[3..=2]);
        println!("{:?}", &TEXT[3..=2]);
        println!("{:?}", &values[3..2]);
    }
    if start == 7 {
        println!("{:?}", &"abc"[9..]);
    }
}

pub fn with_ends_known_later(start: usize, end: usize) {
    let values = spare();
    let first = 1;
    let last = start.min(end);
    let same = first;
    println!("{:?}", &values[first..last]);
    println!("{}", same + end.min(5));
    let mut found = None;
    if end > 2 {
        found = Some(1);
    }
    println!("{:?}", &values[found.unwrap_or(0)..]);
}

pub fn as_receiver(start: usize, end: usize) {
    let values = spare();
    println!("{} {}", values[start..].len(), values[start..].is_empty());
    println!("{:?} {:?}", values[start..].first(), values[start..].last());
    println!("{:?}", values[start..].get(end));
    println!("{}", values[start..].contains(&12));
    println!(
        "{}",
        values[..end].iter().map(|n| *n as usize).sum::<usize>()
    );
    println!("{}", TEXT[end..].len() + TEXT[..end].len());
    println!("{} {}", TEXT[end..].is_empty(), TEXT[end..].to_string());
    println!("{:?}", rows()[start..].concat());
}

pub fn compared(start: usize, end: usize) {
    let values = spare();
    let others = vec![10, 11, 12];
    let text = TEXT.to_string();
    println!("{}", values[..end] == others[..end]);
    println!("{}", values[..end] == others[start..]);
    println!("{}", values[start..] != others);
    println!(
        "{} {}",
        &values[start..] == others,
        others == values[start..]
    );
    println!("{} {}", &text[..end] == "aé", &text[..end] < "b");
    println!("{} {}", text[..end] == TEXT[..end], text == &text[start..]);
    println!("{}", rows()[start..] == rows()[..end]);
}

pub fn as_argument(start: usize, end: usize) {
    let values = spare();
    println!("{}", both(&values[start..], end));
    println!("{}", both(&values[start..], seen(end)));
    println!("{}", both(&values[start..end], seen(end)));
    println!("{}", both_of_text(&TEXT[start..], seen(end)));
    println!(
        "{:?} {:?}",
        first_of(&values, end),
        first_of(&rows()[start..], end)
    );
}

pub fn in_order(start: usize, end: usize) {
    let rows = rows();
    println!("{:?}", &rows[1][seen(start)..seen(end)]);
    println!("{:?}", &row_of(&rows, start)[seen(end)..]);
    println!("{:?}", &rows[start][seen(end)..]);
    println!("{}", both(&rows[seen(start)][..], seen(end)));
    println!("{}", both(&rows[seen(1)][seen(end)..], seen(2)));
}

pub fn in_order_of_checks(start: usize, end: usize) {
    let values = spare();
    println!("{}", both(&values[start..], seen(values[end] as usize)));
    println!(
        "{}",
        (values[..start].len() + seen(end)) * values[end..].len()
    );
}

pub fn in_order_of_checks_without_calls(start: usize, end: usize) {
    let mut rows = rows();
    let values = vec![0, 1, 2];
    println!("{}", values[start] + values[end..].len());
    println!("{}", rows[start][..] == rows[1][end..]);
    println!("{:?}", &rows[start][values[end]..]);
    rows[start][values[end]..].reverse();
    rows[start].push(values[end..].len() as u8);
    rows[start][values[end..].len()] = 5;
    println!("{rows:?}");
}

pub fn beside_changes(start: usize, end: usize) {
    let mut values = spare();
    let found = (
        values[start..].len(),
        grown(&mut values),
        values[..end].len(),
    );
    println!("{found:?} {values:?}");
    let mut count = start;
    let part = &values[count..{
        count += 1;
        count + 1
    }];
    println!("{part:?} {count}");
}

pub fn walked(start: usize, end: usize) {
    let values = spare();
    for value in &values[start..] {
        println!("{value}");
    }
    for value in values[..end].iter() {
        println!("{value}");
    }
    for name in &stocked(None).names[start..] {
        println!("{name}");
    }
}

pub fn shorter_each_time(start: usize, _: usize) {
    let values = spare();
    let mut rest = &values[start..];
    while !rest.is_empty() {
        println!("{rest:?}");
        rest = &rest[1..];
    }
    let mut text = &TEXT[start..];
    while text.len() > 2 {
        text = &text[2..];
        println!("{text}");
    }
}

pub fn chosen(start: usize, end: usize) {
    let values = spare();
    let part = match start {
        0 => &values[..],
        1 => &values[1..end],
        _ => &values[start..],
    };
    let text = if end > 3 { &TEXT[..end] } else { "none" };
    println!("{part:?} {text}");
    let kind = match &TEXT[..start] {
        "" => 0,
        "a" => 1,
        "aé" => 2,
        _ => 3,
    };
    println!("{kind}");
    let cut = |from: usize| values[from..].len();
    println!("{} {}", cut(1), cut(end));
}

pub fn in_fields(start: usize, end: usize) {
    let mut shelf = stocked(Some(Box::new(stocked(None))));
    println!("{:?} {}", shelf.head(end), shelf.tail(start));
    shelf.turned(start, end);
    if let Some(next) = &mut shelf.next {
        next.items[start..].reverse();
        next.rows[start..][0].push(6);
        next.names[..end][0].push_str("!");
    }
    println!("{shelf:?}");
}

pub fn in_boxes(start: usize, end: usize) {
    let mut boxed = Box::new(spare());
    let text = Box::new(TEXT.to_string());
    boxed[start..].reverse();
    println!("{:?} {}", &boxed[..end], &text[start..]);
    println!("{} {:?}", &**text, &**boxed);
}

pub fn dereferenced(start: usize, _: usize) {
    let (values, text) = (spare(), TEXT.to_string());
    let (values, name) = (&values, &text);
    let texts = vec![TEXT, "b"];
    println!("{:?} {} {}", &**values, &**name, &(*name)[start..]);
    for text in texts.iter() {
        println!("{}", &(**text)[..1]);
    }
}

pub fn changed(start: usize, end: usize) {
    let mut values = spare();
    values[start..].reverse();
    println!("{values:?}");
    values[..end].reverse();
    println!("{values:?}");
    values[start..=end].swap(0, 1);
    println!("{values:?}");
    values[start..][..end][0] = 7;
    println!("{values:?}");
    values[..end][start] += 1;
    values[..].reverse();
    values.push(9);
    println!("{values:?}");
}

pub fn changed_inside(start: usize, end: usize) {
    let mut rows = rows();
    rows[1..][0][0] = 8;
    rows[..1][0].push(7);
    rows[start..][0].push(5);
    rows[..=end][0].insert(0, 4);
    println!("{rows:?}");
    println!(
        "{:?} {:?}",
        rows[start..end][0].pop(),
        rows[end..][0].remove(0)
    );
    rows[start..][0].clear();
    rows[start..][0].extend(vec![1, 2]);
    rows[start..end][0] = vec![3];
    rows[start..].reverse();
    println!("{rows:?}");
    let row = &mut rows[start..][0];
    row.push(3);
    println!("{} {rows:?}", grown(&mut rows[..end][0]));
    let mut names = stocked(None).names;
    names[start..][0].push_str("é");
    names[..end][0] += "b";
    println!("{names:?}");
}

pub fn changed_in_order(start: usize, end: usize) {
    let mut values = spare();
    values[seen(start)..seen(end)].swap(seen(0), seen(1));
    println!("{values:?}");
    values[seen(start)..][seen(end)] = seen(3) as u8;
    println!("{values:?}");
    values[..seen(end)][seen(start)] += seen(4) as u8;
    println!("{values:?}");
}

pub fn changed_inside_in_order(start: usize, end: usize) {
    let mut rows = rows();
    rows[seen(start)..][seen(end)].push(seen(6) as u8);
    println!("{rows:?}");
    rows[..=seen(end)][seen(start)].push(1);
    println!("{rows:?}");
    borrowed(&mut rows)[seen(start)..][0].push(seen(2) as u8);
    println!("{rows:?}");
    let mut names = stocked(None).names;
    names[..seen(end)][seen(start)].push_str(&TEXT[..seen(1)]);
    println!("{names:?}");
}

pub fn copied(start: usize, end: usize) {
    let mut rows = rows();
    let before = rows[start..].to_vec();
    let first = rows[..end].to_vec();
    rows[..1][0].push(7);
    rows[..1][0][0] = 70;
    println!("{before:?} {first:?} {rows:?}");
    let mut values = spare();
    values = values[start..].to_vec();
    let same = values[..].to_vec();
    values.push(1);
    values[0] = 2;
    println!("{values:?} {same:?}");
    let mut text = TEXT.to_string();
    let kept = text[end..].to_string();
    text.push('b');
    text = text[start..].to_string();
    text.push('c');
    println!("{kept} {text}");
    values.extend(&same[..1]);
    values.extend_from_slice(&same[1..]);
    println!("{values:?}");
}

pub fn in_other_values(start: usize, end: usize) {
    let values = spare();
    println!("{:?} {:?}", rest_after(&values, start), halves(TEXT, end));
    let cuts = Cuts {
        items: &values[start..],
        text: &TEXT[..end],
    };
    println!("{:?} {}", cuts.items, cuts.text);
    let parts: Vec<&[u8]> = vec![&values, &values[..end], &values[start..end]];
    println!("{parts:?} {:?}", parts.concat());
    let mut found = HashMap::new();
    found.insert("aé".to_string(), rows());
    println!("{:?}", found.get(&TEXT[..end]).is_some());
    println!("{:?}", &found["aé"][start][end..]);
}

pub fn in_closures(start: usize, end: usize) {
    let mut rows = rows();
    let tails: Vec<&[u8]> = rows[..2].iter().map(|row| &row[start..]).collect();
    println!("{tails:?}");
    let mut add = |value: u8| rows[start..][0].push(value);
    add(1);
    add(2);
    let mut turn = |from: usize| rows[from..end].reverse();
    turn(start);
    turn(0);
    println!("{rows:?}");
}

pub fn unused(start: usize, end: usize) {
    let values = spare();
    &values[..end];
    let _ = &TEXT[..end];
    values[start..].len();
    let _ = &values[start..];
    println!("{end}");
}

pub fn before_a_block(start: usize, end: usize) {
    let values = spare();
    let sum = values[start..].len() + {
        println!("block");
        1
    };
    println!("{sum}");
    let mut rows = rows();
    rows[start][seen(end)..2].reverse();
    rows[start][values[start..].len()] = seen(end) as u8;
    println!("{rows:?}");
}
