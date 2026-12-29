use std::collections::HashMap;

#[derive(Debug)]
enum Inner {
    Count(u8),
    Nothing,
}
#[derive(Debug)]
enum Shape {
    Circle(u8),
    Nested(Inner),
    Boxed(Box<Inner>),
    Path(Vec<u8>),
    Empty,
}
use Shape::Circle;

#[derive(Debug)]
struct Inside {
    shape: Shape,
    maybe: Option<Shape>,
    deeper: Box<(Shape, u8)>,
}
#[derive(Debug)]
struct Holder {
    shape: Shape,
    pair: (Shape, u8),
    maybe: Option<Shape>,
    boxed: Box<Shape>,
    list: Vec<Shape>,
    inside: Box<Inside>,
    boxed_pair: Box<(Shape, u8)>,
}

fn run_once(mut step: impl FnMut()) {
    step();
}
fn bump(count: &mut u8, by: u8) {
    *count += by;
}
fn given_back<F: FnMut()>(step: F) -> F {
    step
}

fn moved<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    let mut step;
    {
        if let Circle(n) = a {
            step = move || *n += 1;
        } else {
            return;
        }
    }
    a = b;
    step();
    if let Circle(n) = a {
        *n += 10;
    }
}
fn borrowed<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    let mut step = {
        let Circle(n) = a else { return };
        || *n += 1
    };
    step();
    a = b;
    step();
    if let Circle(n) = a {
        *n += 10;
    }
}
fn from_a_match<'a>(a: &'a mut Shape, b: &'a mut Shape) {
    let mut open = a;
    let mut step = match open {
        Circle(n) => move || *n += 1,
        _ => return,
    };
    open = b;
    run_once(|| step());
    step();
    *open = Shape::Empty;
}
fn passed_on<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    let mut step = {
        let Circle(n) = a else { return };
        given_back(move || *n += 1)
    };
    a = b;
    let mut twice = move || {
        step();
        step();
    };
    twice();
    run_once(twice);
    *a = Shape::Empty;
}
fn in_an_iterator<'a>(mut a: &'a mut Shape, b: &'a mut Shape) -> u8 {
    let list = vec![1, 2, 3];
    let sums = {
        let Circle(n) = a else { return 0 };
        list.iter().map(move |x| {
            *n += x;
            *n
        })
    };
    a = b;
    if let Circle(n) = a {
        *n += 10;
    }
    sums.sum()
}
fn in_a_loop<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    let mut step = loop {
        let Circle(n) = a else { return };
        break move || *n += 1;
    };
    for turn in 0..3 {
        step();
        if turn == 1 {
            a = b;
            break;
        }
    }
    step();
    if let Circle(n) = a {
        *n += 10;
    }
}
fn one_after_another<'a>(mut a: &'a mut Shape, b: &'a mut Shape, c: &'a mut Shape) {
    let mut first = {
        let Circle(n) = a else { return };
        move || *n += 1
    };
    a = b;
    let mut second = {
        let Circle(n) = a else { return };
        move || *n += 2
    };
    a = c;
    second();
    first();
    if let Circle(n) = a {
        *n += 10;
    }
}
fn nested<'a>(mut a: &'a mut Shape, b: &'a mut Shape, c: &'a mut Shape) {
    let mut step = {
        let Shape::Nested(inner) = a else { return };
        let Inner::Count(n) = inner else { return };
        move || *n += 1
    };
    a = b;
    step();
    let mut empty = {
        let Shape::Nested(inner) = a else { return };
        move || {
            if let Inner::Count(n) = inner {
                *n += 1;
            }
            println!("{inner:?}");
            *inner = Inner::Nothing;
        }
    };
    a = c;
    empty();
    *a = Shape::Empty;
}
fn in_a_box<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    let mut step = {
        let Shape::Boxed(inner) = a else { return };
        let Inner::Count(n) = &mut **inner else {
            return;
        };
        move || *n += 1
    };
    a = b;
    step();
    *a = Shape::Empty;
}
fn in_fields<'a>(mut a: &'a mut Holder, b: &'a mut Holder) {
    let mut of_field = {
        let Circle(n) = &mut a.shape else { return };
        move || *n += 1
    };
    let mut of_tuple = {
        let Circle(n) = &mut a.pair.0 else { return };
        move || *n += 2
    };
    let mut of_option = {
        let Some(Circle(n)) = &mut a.maybe else {
            return;
        };
        move || *n += 3
    };
    let mut of_box = {
        let Circle(n) = &mut *a.boxed else { return };
        move || *n += 4
    };
    let mut of_element = {
        let Circle(n) = &mut a.list[0] else { return };
        move || *n += 5
    };
    a = b;
    of_field();
    of_tuple();
    of_option();
    of_box();
    of_element();
    a.shape = Shape::Empty;
}
fn in_fields_behind_a_box<'a>(mut a: &'a mut Holder, b: &'a mut Holder) {
    let mut of_field = {
        let Circle(n) = &mut a.inside.shape else {
            return;
        };
        move || *n += 1
    };
    let mut of_tuple = {
        let Circle(n) = &mut a.boxed_pair.0 else {
            return;
        };
        move || *n += 2
    };
    let mut of_option = {
        let Some(Circle(n)) = &mut a.inside.maybe else {
            return;
        };
        move || *n += 3
    };
    let mut of_deeper = {
        let Circle(n) = &mut a.inside.deeper.0 else {
            return;
        };
        move || *n += 4
    };
    a = b;
    of_field();
    of_tuple();
    of_option();
    of_deeper();
    if let Circle(n) = &mut a.inside.shape {
        *n += 10;
    }
    a.boxed_pair.1 = 5;
}
fn in_maps<'a>(mut a: &'a mut HashMap<u8, Holder>, b: &'a mut HashMap<u8, Holder>) {
    let mut step = {
        let Circle(n) = &mut a.get_mut(&1).unwrap().shape else {
            return;
        };
        move || *n += 1
    };
    a = b;
    step();
    let mut of_option = {
        let Some(Holder {
            pair: (Circle(n), _),
            ..
        }) = a.get_mut(&1)
        else {
            return;
        };
        move || *n += 2
    };
    of_option();
    if let Some(holder) = a.get_mut(&1) {
        holder.shape = Shape::Empty;
    }
}
fn still_open<'a>(mut a: &'a mut Holder, b: &'a mut Holder, c: &'a mut Holder, d: &'a mut Holder) {
    if let Circle(n) = &mut a.inside.shape {
        *n += 1;
        a = b;
        *n += 1;
    }
    if let Circle(n) = &mut a.inside.deeper.0 {
        bump(n, {
            a = c;
            4
        });
    }
    if let Shape::Path(list) = &mut a.boxed_pair.0 {
        list.push({
            a = d;
            list_length(&a.list)
        });
    }
    if let Circle(n) = &mut a.inside.shape {
        *n += 10;
    }
}
fn list_length(list: &[Shape]) -> u8 {
    list.iter().map(|_| 1).sum()
}
fn gone_before<'a>(mut a: &'a mut Shape, b: &'a mut Shape) {
    if let Circle(n) = a {
        let mut step = || *n += 1;
        step();
    }
    a = b;
    if let Circle(n) = a {
        *n += 10;
    }
}
fn holder_of(n: u8) -> Holder {
    Holder {
        shape: Circle(n),
        pair: (Circle(n), n),
        maybe: Some(Circle(n)),
        boxed: Box::new(Circle(n)),
        list: vec![Circle(n)],
        inside: Box::new(Inside {
            shape: Circle(n),
            maybe: Some(Circle(n)),
            deeper: Box::new((Circle(n), n)),
        }),
        boxed_pair: Box::new((Circle(n), n)),
    }
}

pub fn run() {
    let (mut a, mut b) = (Circle(1), Circle(1));
    moved(&mut a, &mut b);
    println!("{a:?} {b:?}");
    borrowed(&mut a, &mut b);
    println!("{a:?} {b:?}");
    in_a_loop(&mut a, &mut b);
    println!("{a:?} {b:?}");
    gone_before(&mut a, &mut b);
    println!("{a:?} {b:?}");
    let sum = in_an_iterator(&mut a, &mut b);
    println!("{sum} {a:?} {b:?}");
    let mut c = Circle(1);
    one_after_another(&mut a, &mut b, &mut c);
    println!("{a:?} {b:?} {c:?}");
    from_a_match(&mut a, &mut b);
    println!("{a:?} {b:?}");
    passed_on(&mut a, &mut c);
    println!("{a:?} {c:?}");
    let mut c = Circle(1);
    let mut a = Shape::Nested(Inner::Count(1));
    let mut b = Shape::Nested(Inner::Count(5));
    nested(&mut a, &mut b, &mut c);
    println!("{a:?} {b:?} {c:?}");
    let mut a = Shape::Boxed(Box::new(Inner::Count(1)));
    in_a_box(&mut a, &mut b);
    println!("{a:?} {b:?}");
    let (mut a, mut b) = (holder_of(1), holder_of(1));
    in_fields(&mut a, &mut b);
    println!("{a:?} {b:?}");
    in_fields_behind_a_box(&mut a, &mut b);
    println!("{a:?} {b:?}");
    let (mut c, mut d) = (holder_of(1), holder_of(1));
    c.boxed_pair.0 = Shape::Path(vec![1]);
    still_open(&mut a, &mut b, &mut c, &mut d);
    println!("{a:?} {b:?} {c:?} {d:?}");
    let (mut one, mut two) = (HashMap::new(), HashMap::new());
    one.insert(1, holder_of(1));
    two.insert(1, holder_of(1));
    in_maps(&mut one, &mut two);
    println!("{one:?} {two:?}");
}
