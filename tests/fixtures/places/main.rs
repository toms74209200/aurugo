mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::{Head, Tail};

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(reason) => {
            let reason: String = match reason.downcast::<String>() {
                Ok(text) => *text,
                Err(reason) => reason.downcast_ref::<&str>().unwrap().to_string(),
            };
            let index = reason.strip_prefix("index out of bounds: the len is ");
            match index.and_then(|index| index.split_once(" but the index is ")) {
                Some((length, index)) => println!("{what} stops at {index} of {length}"),
                None => println!("{what} stops with {reason}"),
            }
        }
    }
}

fn shown(tail: &Tail) -> String {
    let head = tail.head.map_or("None".to_string(), |head| shown_head(head));
    format!("{:?} {} {}", tail.items, tail.count, head)
}

fn shown_head(head: &Head) -> String {
    let tails: Vec<String> = head.tails.iter().map(shown).collect();
    format!("({} | {})", shown(&head.tail), tails.join(" | "))
}

fn flat(options: Vec<Option<u8>>) -> Vec<u8> {
    options.into_iter().map(|a| a.unwrap_or(77)).collect()
}

fn main() {
    set_hook(Box::new(|_| {}));
    static HEAD: Head = Head {
        tail: Tail { items: vec![], count: 1, head: None },
        tails: vec![],
    };
    let lists: [&[u8]; 5] = [&[], &[1], &[3, 4], &[10, 200, 30, 40], &[1, 2, 3, 4, 5, 6]];
    for list in lists.map(|list| list.to_vec()) {
        let l = || list.clone();
        attempt("index_from_the_value", || sample::index_from_the_value(l()));
        attempt("popped_between_operands", || flat(sample::popped_between_operands(l())));
        attempt("lengths_between_changes", || sample::lengths_between_changes(l()));
        attempt("read_through_a_reference", || sample::read_through_a_reference(l()));
        attempt("returned_length_of_moved", || sample::returned_length_of_moved(l()));
        for b in [0, 1, 3, 5] {
            attempt("value_with_branches", || sample::value_with_branches(l(), b));
            attempt("elements_beside_statements", || sample::elements_beside_statements(l(), b));
            for c in [0, 20, 200] {
                attempt("value_before_index", || sample::value_before_index(l(), b, c));
                attempt("value_before_check", || sample::value_before_check(l(), b, c));
                attempt("value_kept", || sample::value_kept(l(), c));
                attempt("calculated", || sample::calculated(l(), b, c));
                attempt("calculated_with_statements", || sample::calculated_with_statements(l(), c));
                attempt("elements_before_calls", || sample::elements_before_calls(&l(), b, c));
            }
            for c in [0, 2, 4] {
                attempt("element_as_value", || sample::element_as_value(l(), b, c));
                attempt("calculated_with_a_reference", || {
                    sample::calculated_with_a_reference(l(), &vec![1, 2], b, c)
                });
            }
        }
        for count in [0, 1, 254] {
            let tail = || Tail { items: l(), count, head: Some(&HEAD) };
            attempt("changed_beside_an_argument", || shown(&sample::changed_beside_an_argument(tail())));
            attempt("in_boxes", || {
                let head = Head { tail: tail(), tails: vec![tail()] };
                let before = shown_head(&head);
                let changed = shown_head(&sample::in_boxes(head.clone()));
                (before == shown_head(&head), changed)
            });
            for c in [1, 200] {
                attempt("elements_in_structs", || {
                    let tails = vec![Tail { items: vec![], count, head: None }, tail()];
                    let found = [0, 1, 2].map(|b| {
                        let tails = tails.clone();
                        catch_unwind(move || shown(&sample::elements_in_structs(&tails, b, c))).is_ok()
                    });
                    (found, shown(&sample::elements_in_structs(&tails, 1, c)))
                });
            }
        }
    }
    let grids = [vec![], vec![vec![1, 2], vec![255]], vec![vec![], vec![7, 8, 9], vec![200; 5]]];
    for grid in grids {
        for b in [0, 1, 2, 5] {
            attempt("rows_with_statements", || sample::rows_with_statements(grid.clone(), b));
            attempt("cleared_rows", || sample::cleared_rows(grid.clone(), b));
            attempt("popped_from_rows", || sample::popped_from_rows(grid.clone(), b).unwrap_or(77));
            for c in [0, 1, 5] {
                attempt("rows", || sample::rows(grid.clone(), b, c));
            }
        }
    }
}
