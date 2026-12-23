mod sample;

use std::fmt::Debug;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

use sample::Shelf;

fn attempt<T: Debug>(what: &str, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value:?}"),
        Err(_) => println!("{what} stops"),
    }
}

fn shown(shelf: &Shelf) -> String {
    format!("{} {:?} {:?}", shelf.label, shelf.books, shelf.rows)
}

fn main() {
    set_hook(Box::new(|_| {}));
    attempt("empty", || sample::empty());
    attempt("without_elements", || sample::without_elements());
    attempt("pushed_length", || sample::pushed_length());
    for a in [0, 1, 6, 127, 200, 255] {
        attempt("listed", || sample::listed(a));
        attempt("in_parentheses", || sample::in_parentheses(a));
        attempt("repeated_as_often_as_written", || sample::repeated_as_often_as_written(a));
        attempt("pushed", || sample::pushed(a));
        attempt("popped", || sample::popped(a).into_iter().map(|a| a.unwrap_or(77)).collect::<Vec<u8>>());
        attempt("cleared", || sample::cleared(a));
        attempt("is_equal_when_cleared", || sample::is_equal_when_cleared(a));
        attempt("sum_of_borrowed", || sample::sum_of_borrowed(a));
        attempt("stocked", || shown(&sample::stocked(a)));
        attempt("element_of_call", || sample::element_of_call(a));
        attempt("from_a_loop", || sample::from_a_loop(a));
        attempt("named_like_go", || sample::named_like_go(a));
        for b in [0, 1, 2, 3, usize::MAX] {
            attempt("assigned", || sample::assigned(b, a));
            attempt("calculated", || sample::calculated(b, a));
            attempt("rows", || sample::rows(a, b));
        }
        for b in [0, 1, 5] {
            attempt("repeated", || sample::repeated(a, b));
        }
    }
    let lists: [&[u8]; 6] = [&[], &[0], &[3, 1, 2], &[9, 9, 1, 0, 200], &[100, 100, 50], &[5; 20]];
    for list in lists {
        attempt("length", || sample::length(&list.to_vec()));
        attempt("length_of_slice", || sample::length_of_slice(list));
        attempt("is_empty", || sample::is_empty(list));
        attempt("last", || sample::last(&list.to_vec()));
        attempt("sum", || sample::sum(&list.to_vec()));
        attempt("sum_of_slice", || sample::sum_of_slice(list));
        attempt("turns", || sample::turns(list));
        attempt("changed_elements", || sample::changed_elements(list.to_vec()));
        attempt("assigned_elements", || sample::assigned_elements(list.to_vec()));
        attempt("by_index", || sample::by_index(list));
        attempt("sorted", || sample::sorted(list.to_vec()));
        attempt("until_empty", || sample::until_empty(list.to_vec()));
        attempt("drained", || sample::drained(list.to_vec()));
        attempt("passed_as_slices", || sample::passed_as_slices(list.to_vec()));
        attempt("at_the_largest_index", || sample::at_the_largest_index(list));
        for b in [0, 2, 4, 5, usize::MAX] {
            attempt("at", || sample::at(list, b));
            attempt("found_at", || sample::found_at(list, b).unwrap_or(77));
        }
        for b in [0, 5, 150] {
            attempt("first_above", || sample::first_above(list, b).unwrap_or(77));
        }
    }
    for rows in [
        vec![],
        vec![vec![1, 2], vec![0, 3], vec![4, 6, 5], vec![]],
        vec![vec![1, 9, 2], vec![3]],
    ] {
        attempt("with_labels", || sample::with_labels(&rows));
    }
    let strings = ["ab".to_string(), "é".to_string()];
    attempt("joined_sizes", || sample::joined_sizes(&["ab", "é", ""]));
    attempt("first_of_strings", || sample::first_of_strings(&strings.to_vec()).is_some_and(|a| a == "ab"));
    attempt("first_of_strings", || sample::first_of_strings(&vec![]).is_some());
    attempt("of_references", || sample::of_references(&strings[1], "abc"));
    for b in 0..3 {
        attempt("relabeled", || {
            let shelves = vec![sample::stocked(1), sample::stocked(2)];
            sample::relabeled(shelves, b).iter().map(shown).collect::<Vec<_>>().concat()
        });
    }
}
