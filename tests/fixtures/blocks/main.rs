mod sample;

use std::fmt::Display;
use std::panic::{UnwindSafe, catch_unwind, set_hook};

fn show<T: Display>(what: String, calculate: impl FnOnce() -> T + UnwindSafe) {
    match catch_unwind(calculate) {
        Ok(value) => println!("{what} = {value}"),
        Err(payload) => println!("{what} stops: {}", payload.downcast_ref::<&str>().unwrap()),
    }
}

fn main() {
    set_hook(Box::new(|_| ()));
    for which in [false, true] {
        show(format!("literals_in_branches {which}"), || {
            sample::literals_in_branches(which)
        });
        for a in [0, 1, 7, 255] {
            show(format!("if_in_let {a} {which}"), || {
                sample::if_in_let(a, which)
            });
        }
        for a in [i16::MIN, -1, 0, 5, i16::MAX] {
            show(format!("if_before_an_operator {a} {which}"), || {
                sample::if_before_an_operator(a, which)
            });
        }
    }
    for a in [0, 3, 6, 7, 10, 115, 200, 255] {
        show(format!("literals_in_blocks {a}"), || {
            sample::literals_in_blocks(a)
        });
        show(format!("shadow_in_blocks {a}"), || {
            sample::shadow_in_blocks(a)
        });
        show(format!("block_at_the_end {a}"), || {
            sample::block_at_the_end(a)
        });
        show(format!("count_down {a}"), || sample::count_down(a));
        for b in [0, 1, 3, 5, 100, 195] {
            show(format!("ladder_of_blocks {a} {b}"), || {
                sample::ladder_of_blocks(a, b)
            });
            for c in [0, 6, 100, 255] {
                show(format!("order_of_calculations {a} {b} {c}"), || {
                    sample::order_of_calculations(a, b, c)
                });
            }
        }
    }
    for a in [false, true] {
        for b in [false, true] {
            for c in [false, true] {
                show(format!("order_of_operands {a} {b} {c}"), || {
                    sample::order_of_operands(a, b, c)
                });
                show(format!("order_of_arguments {a} {b} {c}"), || {
                    sample::order_of_arguments(a, b, c)
                });
                show(format!("order_of_comparison {a} {b} {c}"), || {
                    sample::order_of_comparison(a, b, c)
                });
                show(format!("order_of_nested_blocks {a} {b} {c}"), || {
                    sample::order_of_nested_blocks(a, b, c)
                });
                show(format!("order_of_condition {a} {b} {c}"), || {
                    sample::order_of_condition(a, b, c)
                });
                show(format!("skipped_by_and {a} {b} {c}"), || {
                    sample::skipped_by_and(a, b, c)
                });
                show(format!("skipped_by_or {a} {b} {c}"), || {
                    sample::skipped_by_or(a, b, c)
                });
                show(format!("skipped_in_operand {a} {b} {c}"), || {
                    sample::skipped_in_operand(a, b, c)
                });
            }
        }
    }
}
