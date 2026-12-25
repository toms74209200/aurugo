pub struct Point {
    pub x: i32,
    pub y: Box<i32>,
    pub list: Vec<Box<i32>>,
}

fn made(x: i32) -> Box<Point> {
    Box::new(Point { x, y: Box::new(x + 1), list: vec![Box::new(x + 2), Box::new(x + 3)] })
}

fn show(point: &Point) -> String {
    format!("{} {} {} {}", point.x, point.y, point.list[0], point.list[1])
}

fn set(value: &mut i32, to: i32) -> i32 {
    *value += to;
    *value
}

fn replace(value: &mut Box<i32>, to: i32) -> i32 {
    *value = Box::new(to);
    to
}

fn move_to(point: &mut Point, x: i32) -> i32 {
    point.x = x;
    *point.y += x;
    x
}

fn renew(value: &mut Box<Point>, x: i32) -> i32 {
    *value = made(x);
    x
}

pub fn references(a: i32) -> String {
    let mut b = made(a);
    set(&mut b.y, 1);
    set(&mut *b.y, 2);
    set(&mut b.list[1], 3);
    replace(&mut b.list[0], 4);
    move_to(&mut b, 5);
    let c = &mut b;
    c.x += 1;
    move_to(c, c.x * 2);
    renew(c, a * 2);
    move_to(&mut *c, 3);
    let y = &mut c.y;
    **y += 1;
    set(y, 1);
    *y = Box::new(**y * 2);
    let inner = &mut **c;
    inner.list.push(Box::new(1));
    *inner.list[2] += 1;
    show(&b)
}

pub fn order(a: i32) -> String {
    let mut b = made(a);
    let first = b.x + renew(&mut b, a + 5) * b.x;
    let second = *b.y + move_to(&mut b, 7) + *b.y;
    b.x = renew(&mut b, 9) + b.x;
    b.x += renew(&mut b, 10);
    *b.y = move_to(&mut b, 11);
    *b.y += renew(&mut b, 12);
    let parts = (b.x, *b.y, renew(&mut b, 13), b.x, *b.y);
    let list = vec![*b.list[0], set(&mut b.list[0], 5), *b.list[0]];
    let mut c = Box::new(a);
    *c = replace(&mut c, 3) + *c;
    *c += replace(&mut c, 4);
    let text = format!("{first} {second} {} {} {} {} {}", parts.0, parts.1, parts.2, parts.3, parts.4);
    format!("{text} {} {} {} {c} {}", list[0], list[1], list[2], show(&b))
}

pub fn moved_while_changed(a: i32) -> String {
    let mut b = Box::new(a);
    let c = eaten(b, {
        b = Box::new(a + 1);
        *b
    });
    let mut d = made(a);
    let e = *d;
    *d = Point { x: 100, ..*made(1) };
    let mut y = e.y;
    *y += 50;
    format!("{c} {b} {} {y} {}", show(&d), e.x)
}

fn eaten(value: Box<i32>, other: i32) -> i32 {
    *value * 10 + other
}

pub fn closures(a: i32) -> String {
    let mut b = made(a);
    let mut change = |by: i32| {
        b.x += by;
        *b.y += by * 2;
        b.x
    };
    let first = change(1) + change(2);
    let mut renewed = |x: i32| {
        b = made(x);
        x
    };
    let second = renewed(3);
    *b.y = renewed(4) + second;
    let read = |by: i32| b.x + *b.y + by;
    let third = read(1) * read(2);
    b.x = 0;
    let mut own = {
        let mut count = Box::new(a);
        move || {
            *count += 1;
            *count
        }
    };
    let fourth = own() * own();
    let on_box = |value: &mut Box<i32>| **value *= 3;
    on_box(&mut b.y);
    format!("{first} {second} {third} {fourth} {}", show(&b))
}

pub fn places(a: i32) -> String {
    let mut b = Box::new((a, a + 1));
    (b.0, b.1) = (b.1, b.0);
    let mut c = Box::new(9);
    let mut index = 0;
    let mut list = vec![Box::new(1), Box::new(2), Box::new(3)];
    (*c, list[index], index) = (b.0, Box::new(*c), 1);
    *list[index] += 5;
    list[2] = list[1].clone();
    *list[1] += 1;
    while index < 3 {
        let place = &mut list[index];
        **place += 1;
        *place = Box::new(**place * 2);
        index += 1;
    }
    let mut deep = Box::new(Box::new(a));
    **deep += 1;
    *deep = Box::new(**deep + 1);
    set(&mut deep, 1);
    format!("{} {} {c} {} {} {} {deep}", b.0, b.1, list[0], list[1], list[2])
}

pub enum State {
    Wait(Box<i32>),
    Run(i32, Option<Box<State>>),
}

fn step(state: &mut State) -> i32 {
    match state {
        State::Wait(left) if **left > 1 => {
            **left -= 1;
            0
        }
        State::Wait(left) => {
            let next = Box::new(State::Wait(Box::new(**left + 3)));
            *state = State::Run(1, Some(next));
            1
        }
        State::Run(count, Some(inside)) => {
            *count += 1;
            let found = step(inside);
            if *count > 4 {
                **inside = State::Run(found, None);
            }
            *count * 2 + step(inside)
        }
        State::Run(count, inside) => {
            *inside = Some(Box::new(State::Wait(Box::new(*count))));
            *count = 0;
            3
        }
    }
}

pub fn states(a: i32) -> String {
    let mut state = State::Wait(Box::new(a % 3));
    let mut text = String::new();
    for _ in 0..12 {
        text += &format!("{},", step(&mut state));
    }
    text
}
