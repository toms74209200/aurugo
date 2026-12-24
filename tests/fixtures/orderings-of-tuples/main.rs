mod sample;

fn main() {
    for a in [0, 1, 2] {
        for b in [0, 1, 2] {
            println!("less {}", sample::less((a, 1), (b, a)));
            println!("greater {}", sample::greater(&(a, 1), &(b, a)));
            println!("single {}", sample::single((1,), (b as i8,)));
            println!("generic {}", sample::generic(a, b));
            println!("guard {}", sample::guard((a * 3, 6), (b * 3, a * 4)));
            for c in [0, 1] {
                println!(
                    "less_or_equal {}",
                    sample::less_or_equal((1, a, 1), (1, b, c))
                );
            }
        }
        println!("known_later {}", sample::known_later(a));
        println!("changed {}", sample::changed(a));
        println!("calls {}", sample::calls(a + 1));
        for b in ["a", "b", "c"] {
            println!("literals {}", sample::literals(a, b, 'c'));
            println!("literals {}", sample::literals(a, b, 'd'));
        }
    }
    let nan = f64::NAN;
    for a in [1.5, 2.5, nan] {
        for b in [1.5, nan] {
            for text in ["", "a", "b"] {
                let first = ('a', (a, "a".to_string()));
                let second = ('a', (b, text.to_string()));
                println!(
                    "greater_or_equal {}",
                    sample::greater_or_equal(&first, &second)
                );
            }
        }
    }
    for a in [(0, 0), (1, 5), (3, 4), (7, 7)] {
        println!(
            "conditions {}",
            sample::conditions(a, &[(0, 9), (1, 4), (3, 3)])
        );
    }
    let list = [
        (1, "b".to_string()),
        (2, "a".to_string()),
        (2, "b".to_string()),
    ];
    println!("largest {}", sample::largest(&list));
}
