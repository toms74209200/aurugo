mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Inner, Label, Link, Node, Outer, Shape};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn show(node: Node) -> (u8, u8, u8, Option<u8>) {
    let Link { next, label } = node.link;
    (node.number, label.first, label.second, next.map(|next| next.number))
}

const NEXT: &Node = &Node {
    link: Link { next: None, label: Label { first: 3, second: 4 } },
    number: 9,
};

fn main() {
    set_hook(Box::new(|_| {}));
    let bytes = [0, 1, 2, 3, 4, 5, 6, 77, 78, 127, 128, 254, 255];
    for a in bytes {
        attempt("one_after_the_other", || sample::one_after_the_other(a));
        attempt("typed_later", || sample::typed_later(a.into()));
        attempt("assigned_later", || sample::assigned_later(a));
        attempt("never_read", || sample::never_read(a));
        attempt("read_before_the_change", || sample::read_before_the_change(a));
        attempt("compared_before_the_change", || sample::compared_before_the_change(a));
        attempt("value_of_option_before_the_change", || {
            sample::value_of_option_before_the_change(Some(a))
        });
        attempt("in_an_arm", || sample::in_an_arm(Some(a)));
        attempt("left_to_the_caller", || {
            sample::left_to_the_caller(Inner { count: a, shape: Shape::Dot })
        });
        for shape in [Shape::Dot, Shape::Square(a), Shape::Square(77)] {
            for b in bytes {
                let inner = Inner { count: a, shape };
                attempt("from_branches", || sample::from_branches(b, shape));
                attempt("of_a_parameter", || sample::of_a_parameter(b, inner).count);
                attempt("in_nested_fields", || {
                    let outer = Outer { inner, limit: Some(76) };
                    let Outer { inner, limit } = sample::in_nested_fields(outer, b);
                    let side = match inner.shape {
                        Shape::Dot => None,
                        Shape::Square(side) => Some(side),
                    };
                    (inner.count, side, limit)
                });
            }
        }
        for b in bytes {
            let label = Label { first: a, second: b };
            attempt("fields_before_the_change", || {
                let Label { first, second } = sample::fields_before_the_change(label);
                (first, second)
            });
            attempt("after_a_borrow", || {
                let Label { first, second } = sample::after_a_borrow(label);
                (first, second)
            });
            let node = Node { link: Link { next: None, label }, number: a };
            attempt("in_boxes", || show(sample::in_boxes(node, Some(NEXT))));
            attempt("in_boxes", || show(sample::in_boxes(node, None)));
            attempt("whole_box", || sample::whole_box(node, *NEXT));
            attempt("whole_box", || sample::whole_box(*NEXT, node));
        }
        for b in [false, true] {
            attempt("conditions", || sample::conditions(b, a));
        }
    }
    attempt("in_an_arm", || sample::in_an_arm(None));
    attempt("value_of_option_before_the_change", || {
        sample::value_of_option_before_the_change(None)
    });
    for b in [false, true] {
        println!("strings = {}", sample::strings("a".to_string(), b));
    }
}
