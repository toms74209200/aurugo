#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Dot,
    Square(u8),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inner {
    pub count: u8,
    pub shape: Shape,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outer {
    pub inner: Inner,
    pub limit: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    pub next: Option<&'static Node>,
    pub label: Label,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub link: Link,
    pub number: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Label {
    pub first: u8,
    pub second: u8,
}

pub fn less(a: u8, b: u8) -> u8 {
    a - b
}

pub fn one_after_the_other(a: u8) -> u8 {
    let mut b = a;
    b = b + 1;
    let c = b;
    b = 7;
    let mut b: u8 = b + c;
    b = b * 2;
    b
}

pub fn of_a_parameter(mut a: u8, mut b: Inner) -> Inner {
    a = a + 1;
    b.count = a;
    b
}

pub fn left_to_the_caller(a: Inner) -> bool {
    let b = of_a_parameter(5, a);
    a == b
}

pub fn typed_later(a: u64) -> u64 {
    let mut b = 0;
    let mut c = None;
    if a > 2 {
        b = a;
        c = Some(b - 1);
    }
    match c {
        Some(d) => d,
        None => b,
    }
}

pub fn assigned_later(a: u8) -> u8 {
    let b;
    let c: u8;
    if a == 0 {
        b = 1;
        c = 2;
    } else {
        c = a;
        b = if a < 5 { c } else { return 100 };
    }
    b + c
}

pub fn never_read(a: u8) -> u8 {
    let mut b = a;
    b = a - 1;
    let c: u8;
    c = a - 2;
    let mut d = Label { first: a, second: a };
    d.first = a - 3;
    a
}

pub fn read_before_the_change(mut a: u8) -> u8 {
    let b = a + { a = 2; a };
    let c = less(a, { a = a - 1; a });
    let d = a + 1 + { a = 9; 1 } + a;
    b + c + d
}

pub fn compared_before_the_change(mut a: u8) -> bool {
    a == { a = a + 1; a } || a > { a = 3; a } && a + 1 == { a = 4; a }
}

pub fn fields_before_the_change(mut a: Label) -> Label {
    let b = Label { first: a.first, second: { a.first = 5; a.second } };
    Label { first: less(a.first, { a = b; 1 }), second: a.first }
}

pub fn value_of_option_before_the_change(mut a: Option<u8>) -> Option<u8> {
    let b = a? + { a = Some(1); a? };
    a = Some(a? + b);
    a
}

pub fn from_branches(a: u8, b: Shape) -> u8 {
    let mut c = 0;
    c = if a == 1 { c + 1 } else if a == 2 { return c } else { a };
    c = match b {
        Shape::Dot => c,
        Shape::Square(d) => {
            c = d;
            c + 1
        }
    };
    c = {
        let c = c / 2;
        c
    };
    c
}

pub fn conditions(a: bool, b: u8) -> bool {
    let mut c = a;
    c = c && { c = b > 1; c };
    c = c || { c = b > 5; !c };
    c
}

pub fn in_an_arm(a: Option<u8>) -> u8 {
    let mut b = a;
    let mut c = 0;
    match b {
        Some(d) => {
            b = None;
            c = d;
        }
        None => b = Some(3),
    }
    match b {
        Some(d) => c = d + 1,
        None => c = c + 100,
    }
    c
}

pub fn in_nested_fields(mut a: Outer, b: u8) -> Outer {
    let before = a;
    a.inner.count = b;
    a.inner.shape = Shape::Square(before.inner.count);
    a.limit = if b == 0 { None } else { Some(a.inner.count - 1) };
    if a == before {
        a.inner = Inner { count: 77, shape: Shape::Dot };
    }
    a
}

pub fn after_a_borrow(mut a: Label) -> Label {
    let b = &a;
    let c = *b;
    let d = b.first;
    a.first = 50;
    let mut e = &c;
    let f = e.first;
    e = &a;
    Label { first: d + f, second: e.first }
}

pub fn in_boxes(mut a: Node, b: Option<&'static Node>) -> Node {
    let before = a;
    a.link.label.first = a.link.label.second + 1;
    a.link.label.second = before.link.label.first;
    a.link.next = b;
    a.number = match a.link.next {
        Some(node) => node.number,
        None => a.link.label.first,
    };
    a
}

pub fn whole_box(mut a: Node, b: Node) -> bool {
    let c = a;
    a.link = b.link;
    a.link.label = Label { first: less(a.link.label.first, { a.number = 1; 1 }), second: 0 };
    a == c
}

pub fn strings(a: String, b: bool) -> String {
    let mut c = "none";
    let mut d = a;
    if b {
        c = "some";
        d = c.to_string();
    }
    if c == "none" { d } else { c.to_string() }
}
