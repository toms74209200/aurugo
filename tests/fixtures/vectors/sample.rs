pub struct Shelf {
    pub label: String,
    pub books: Vec<u8>,
    pub rows: Vec<Vec<u8>>,
}

pub fn empty() -> Vec<u8> {
    Vec::new()
}

pub fn listed(a: u8) -> Vec<u8> {
    vec![a, 2, a / 2,]
}

pub fn in_parentheses(a: u8) -> Vec<u8> {
    vec!(a, 1)
}

pub fn without_elements() -> Vec<u8> {
    vec![]
}

pub fn repeated(a: u8, b: usize) -> Vec<u8> {
    vec![a; b]
}

pub fn repeated_as_often_as_written(a: u8) -> Vec<u8> {
    vec![a; 3]
}

pub fn pushed(a: u8) -> Vec<u8> {
    let mut b = Vec::new();
    b.push(a);
    b.push(a / 2);
    b.push(7);
    b
}

pub fn pushed_length() -> Vec<usize> {
    let mut a = Vec::new();
    a.push(a.len());
    a.push(a.len());
    a
}

pub fn popped(a: u8) -> Vec<Option<u8>> {
    let mut b = vec![a];
    b.pop();
    b.push(4);
    let first = b.pop();
    vec![first, b.pop()]
}

pub fn cleared(a: u8) -> Vec<u8> {
    let mut b = vec![a, a];
    b.clear();
    b.push(9);
    b
}

pub fn is_equal_when_cleared(a: u8) -> bool {
    let mut b = vec![a, a];
    b.clear();
    b == Vec::new()
}

pub fn length(a: &Vec<u8>) -> usize {
    a.len()
}

pub fn length_of_slice(a: &[u8]) -> usize {
    a.len()
}

pub fn is_empty(a: &[u8]) -> bool {
    a.is_empty()
}

pub fn at(a: &[u8], b: usize) -> u8 {
    a[b]
}

pub fn at_the_largest_index(a: &[u8]) -> u8 {
    a[18446744073709551615]
}

pub fn found_at(a: &[u8], b: usize) -> Option<u8> {
    match a.get(b) {
        Some(c) => Some(*c),
        None => None,
    }
}

pub fn last(a: &Vec<u8>) -> u8 {
    a[a.len() - 1]
}

pub fn assigned(a: usize, b: u8) -> Vec<u8> {
    let mut c = vec![1, 2, 3];
    c[a] = b;
    c[0] = b / 2;
    c
}

pub fn calculated(a: usize, b: u8) -> Vec<u8> {
    let mut c = vec![1, 2, 3];
    c[a] += b;
    c[0] *= 2;
    c[1] -= 1;
    c[2] /= 2;
    c[2] %= 5;
    c
}

pub fn sum(a: &Vec<u8>) -> u8 {
    let mut sum = 0;
    for b in a {
        sum += b;
    }
    sum
}

pub fn sum_of_slice(a: &[u8]) -> u8 {
    let mut sum = 0;
    for b in a {
        sum += *b;
    }
    sum
}

pub fn sum_of_borrowed(a: u8) -> u8 {
    let b = vec![a, 1];
    let mut sum = 0;
    for c in &b {
        sum += c;
    }
    for c in b {
        sum += c;
    }
    sum
}

pub fn turns(a: &[u8]) -> u8 {
    let mut turns = 0;
    for _ in a {
        turns += 1;
    }
    for unused in a {
        turns += 1;
    }
    turns
}

pub fn changed_elements(a: Vec<u8>) -> Vec<u8> {
    let mut changed = Vec::new();
    for mut b in a {
        b /= 2;
        changed.push(b);
    }
    changed
}

pub fn assigned_elements(a: Vec<u8>) -> u8 {
    let mut turns = 0;
    for mut b in a {
        b = 1;
        turns += 1;
    }
    turns
}

pub fn first_above(a: &[u8], limit: u8) -> Option<u8> {
    for b in a {
        if *b > limit {
            return Some(*b);
        }
    }
    None
}

pub fn with_labels(a: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut found = Vec::new();
    'rows: for row in a {
        for value in row {
            if *value == 0 {
                continue 'rows;
            }
            if *value == 9 {
                break 'rows;
            }
            if *value > 5 {
                break;
            }
            found.push(*value);
        }
        found.push(100);
    }
    found
}

pub fn by_index(a: &[u8]) -> Vec<u8> {
    let mut turned = Vec::new();
    for b in 0..a.len() {
        turned.push(a[a.len() - 1 - b]);
    }
    turned
}

pub fn sorted(a: Vec<u8>) -> Vec<u8> {
    let mut a = a;
    for end in 1..a.len() {
        let mut b = end;
        while b > 0 && a[b - 1] > a[b] {
            let lower = a[b];
            a[b] = a[b - 1];
            a[b - 1] = lower;
            b -= 1;
        }
    }
    a
}

pub fn until_empty(a: Vec<u8>) -> u8 {
    let mut rest = a;
    let mut turns = 0;
    while !rest.is_empty() {
        rest.pop();
        turns += 1;
    }
    turns
}

pub fn drained(a: Vec<u8>) -> u8 {
    let mut rest = a;
    let mut sum = 0;
    loop {
        match rest.pop() {
            Some(b) => sum += b,
            None => break,
        }
    }
    sum
}

pub fn joined_sizes(a: &[&str]) -> usize {
    let mut size = 0;
    for b in a {
        size += b.len();
    }
    size
}

pub fn first_of_strings(a: &Vec<String>) -> Option<&String> {
    a.get(0)
}

pub fn rows(a: u8, b: usize) -> Vec<Vec<u8>> {
    let mut rows = vec![vec![a; 2], Vec::new(), vec![1, 2, 3]];
    rows[1].push(a);
    rows[b].push(5);
    rows[2][b] = 9;
    rows[2][0] += 1;
    rows[0].pop();
    rows
}

pub fn stocked(a: u8) -> Shelf {
    let mut shelf = Shelf {
        label: "a".to_string(),
        books: vec![a],
        rows: vec![],
    };
    shelf.books.push(3);
    shelf.books[0] = 4;
    shelf.rows.push(vec![a, a]);
    shelf.rows[0][1] = 8;
    shelf.rows[0].push(a);
    shelf
}

pub fn relabeled(a: Vec<Shelf>, b: usize) -> Vec<Shelf> {
    let mut shelves = a;
    shelves[b].label = "changed".to_string();
    shelves[b].books = vec![1];
    shelves[b].books.push(2);
    shelves
}

pub fn passed_as_slices(a: Vec<u8>) -> u8 {
    let b: &[u8] = &a;
    let c = if a.is_empty() { &a } else { b };
    sum_of_slice(&a) / 2 + sum_of_slice(b) / 4 + sum(&a) / 4 + at(c, 0)
}

pub fn of_references(a: &String, b: &str) -> usize {
    let c = vec![a, b];
    let d: Vec<&str> = vec![a, "c"];
    joined_sizes(&c) + joined_sizes(&d)
}

pub fn element_of_call(a: u8) -> u8 {
    listed(a)[1] + vec![a / 4, 1][0]
}

pub fn from_a_loop(a: u8) -> Vec<u8> {
    let b = vec![a, 1, 2];
    loop {
        break b;
    }
}

pub fn named_like_go(append: u8) -> Vec<u8> {
    let slices = vec![append; 2];
    let delete = slices;
    let maps = delete;
    maps
}
