mod sample;

fn main() {
    for a in [i64::MIN, 0, i64::MAX - 1, i64::MAX] {
        println!("comparison {a} {}", sample::type_from_comparison(a));
    }
    for a in [0, u64::MAX - 1, u64::MAX] {
        println!("argument {a} {}", sample::type_from_argument(a));
    }
    for highest in [false, true] {
        println!("result {highest} {}", sample::type_from_result(highest));
    }
    for a in [0, 1, 100, 101, 254, 255] {
        println!("other_local {a} {}", sample::type_from_other_local(a));
        println!("other_type {a} {}", sample::shadow_with_other_type(a));
        println!("never_read {a} {}", sample::never_read(a));
        for inside in [false, true] {
            println!(
                "branches {a} {inside} {}",
                sample::shadow_in_branches(a, inside)
            );
        }
    }
    for range in [0, 1] {
        for uint8 in [false, true] {
            for upper in [false, true] {
                println!(
                    "go_words {range} {uint8} {upper} {}",
                    sample::go_words(0, range, uint8, upper)
                );
            }
        }
    }
}
