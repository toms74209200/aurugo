#[derive(Debug, Clone, PartialEq)]
pub struct Tail {
    pub items: Vec<u8>,
    pub count: u8,
    pub head: Option<&'static Head>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    pub tail: Tail,
    pub tails: Vec<Tail>,
}

fn checked(a: usize, limit: usize) -> usize {
    if a < limit { a } else { a + 18446744073709551615 }
}

fn doubled(a: u8) -> u8 {
    a * 2
}

fn sized(a: u8) -> usize {
    let mut size = 0;
    for _ in 0..a {
        size += 1;
    }
    size
}

fn same(a: usize) -> usize {
    a
}

pub fn value_before_index(a: Vec<u8>, b: usize, c: u8) -> Vec<u8> {
    let mut v = a;
    v[checked(b, 4)] = doubled(c);
    v
}

pub fn value_before_check(a: Vec<u8>, b: usize, c: u8) -> Vec<u8> {
    let mut v = a;
    v[b] = doubled(c);
    v
}

pub fn element_as_value(a: Vec<u8>, b: usize, c: usize) -> Vec<u8> {
    let mut v = a;
    v[same(b)] = v[c];
    v[b] = v[same(c)];
    v
}

pub fn index_from_the_value(a: Vec<u8>) -> Vec<u8> {
    let mut v = a;
    let mut i = 0;
    v[i] = {
        i = 1;
        7
    };
    v[{
        i += 1;
        i
    }] = 9;
    v
}

pub fn value_kept(a: Vec<u8>, b: u8) -> Vec<u8> {
    let mut v = a;
    let mut c = b;
    v[{
        c = 1;
        0
    }] = c;
    v
}

pub fn value_with_branches(a: Vec<u8>, b: usize) -> Vec<u8> {
    let mut v = a;
    v[b] = if b > 1 { 1 } else { 2 };
    v[same(b)] = match b {
        0 => 3,
        _ => v[0],
    };
    v
}

pub fn calculated(a: Vec<u8>, b: usize, c: u8) -> Vec<u8> {
    let mut v = a;
    v[checked(b, 4)] += doubled(c);
    v[b] += v[0];
    v
}

pub fn calculated_with_statements(a: Vec<u8>, b: u8) -> Vec<u8> {
    let mut v = a;
    let mut i = 0;
    let mut c = b;
    v[{
        i += 1;
        i
    }] += c;
    v[{
        c = 0;
        i
    }] += c + 1;
    v
}

pub fn calculated_with_a_reference(a: Vec<u8>, b: &Vec<u8>, c: usize, d: usize) -> Vec<u8> {
    let mut v = a;
    for e in b {
        v[checked(c, 4)] += e;
    }
    let mut f = d;
    for e in b {
        v[f] += {
            f = c;
            e
        };
    }
    v
}

pub fn rows(a: Vec<Vec<u8>>, b: usize, c: usize) -> Vec<Vec<u8>> {
    let mut v = a;
    v[same(b)][checked(c, 4)] = 1;
    v[b][c] = doubled(100);
    v[b][c] += 1;
    v[checked(b, 4)][same(c)] += 1;
    v
}

pub fn rows_with_statements(a: Vec<Vec<u8>>, b: usize) -> Vec<Vec<u8>> {
    let mut v = a;
    let mut i = b;
    v[i][{
        i = 0;
        1
    }] = 6;
    v[i].push({
        i = 1;
        5
    });
    v[i].push(doubled(7));
    v[same(b)].push(3);
    v
}

pub fn in_boxes(a: Head) -> Head {
    let mut h = a;
    h.tail.items.push(1);
    h.tail.items[0] = 5;
    h.tail.items[1] += h.tail.count;
    h.tail.count = 9;
    h.tails.push(h.tail.clone());
    h.tail.items.pop();
    let last = h.tail.items.pop();
    h.tails[0].count = match last {
        Some(b) => b,
        None => 77,
    };
    h.tails[0].items.push(h.tail.count);
    h.tail.items.clear();
    h
}

pub fn changed_beside_an_argument(a: Tail) -> Tail {
    let mut t = a;
    t.items.push({
        t.count = 3;
        4
    });
    t
}

pub fn popped_between_operands(a: Vec<u8>) -> Vec<Option<u8>> {
    let mut v = a;
    vec![Some(v[0]), v.pop(), Some(v[0]), v.pop(), v.pop()]
}

pub fn lengths_between_changes(a: Vec<u8>) -> Vec<usize> {
    let mut v = a;
    vec![
        v.len(),
        {
            v.push(1);
            v.len()
        },
        {
            v.clear();
            v.len()
        },
        v.len(),
    ]
}

pub fn read_through_a_reference(a: Vec<u8>) -> Vec<usize> {
    let mut v = a;
    let r = &v;
    vec![r.len(), sized(r[0]), {
        v[0] = 9;
        v.push(2);
        sized(v[0])
    }]
}

pub fn elements_before_calls(a: &Vec<u8>, b: usize, c: u8) -> bool {
    a[b] < doubled(c) && a[b] / 2 == doubled(a[0]) / 2 || a.len() > b + 1 && a[b] == a[b + 1]
}

pub fn elements_in_structs(a: &Vec<Tail>, b: usize, c: u8) -> Tail {
    Tail {
        items: vec![a[b].items[0], doubled(c), a[0].count],
        count: a[b].count,
        head: a[b].head,
    }
}

pub fn elements_beside_statements(a: Vec<u8>, b: usize) -> u8 {
    let mut v = a;
    v[b] / 2 + {
        v[b] = 2;
        v.push(3);
        v[b]
    } + v[b]
}

pub fn popped_from_rows(a: Vec<Vec<u8>>, b: usize) -> Option<u8> {
    let mut v = a;
    v[same(b)].pop();
    v[checked(b, 2)].pop()
}

pub fn returned_length_of_moved(a: Vec<u8>) -> Vec<u8> {
    let mut v = a;
    let w = v;
    v = vec![7];
    v.push(8);
    if w.len() > 2 { w } else { v }
}

pub fn copied(a: &Head) -> Head {
    a.clone()
}

pub fn cleared_rows(a: Vec<Vec<u8>>, b: usize) -> Vec<Vec<u8>> {
    let mut v = a;
    let c = b;
    v[{
        let d = c;
        d
    }]
    .clear();
    v[same(b)].clear();
    v
}
