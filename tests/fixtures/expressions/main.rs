mod sample;

fn main() {
    for a in [false, true] {
        for b in [false, true] {
            for c in [false, true] {
                println!(
                    "logic {a} {b} {c} {} {} {} {} {}",
                    sample::or_of_and(a, b, c),
                    sample::and_of_or(a, b, c),
                    sample::equal_on_the_left(a, b, c),
                    sample::equal_on_the_right(a, b, c),
                    sample::grouped_on_the_right(a, b, c)
                );
            }
        }
    }
    for a in [i16::MIN, -5, -4, -1, 0, 4, 5, 127, i16::MAX] {
        println!("literal_on_the_left {a} {}", sample::literal_on_the_left(a));
        for b in [i16::MIN, -1, 0, i16::MAX] {
            println!(
                "negated_comparison {a} {b} {}",
                sample::negated_comparison(a, b)
            );
        }
    }
    println!("literals_only {}", sample::literals_only());
    println!("lowest {}", sample::lowest());
    for a in [0, 1, 2, 3, 4, 10, 11, 255] {
        println!("match {a} {}", sample::r#match(a));
        for b in [0, 10, 11, 255] {
            println!(
                "calls {a} {b} {} {}",
                sample::calls_in_calls(a, b),
                sample::highest(a, b)
            );
        }
    }
}
