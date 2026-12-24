mod sample;

use sample::{Brackets, Report};

fn main() {
    println!("known_numbers {}", sample::known_numbers());
    for index in 0..6 {
        println!("numbers {}", sample::numbers(sample::status_of(index)));
        println!("name {}", sample::name(sample::status_of(index)));
    }
    let levels = [0, 1, 2].map(sample::level_of);
    for level in levels {
        println!("describe {} {level:?}", sample::describe(level));
        for other in levels {
            println!("is_above {}", sample::is_above(&level, other));
        }
        println!("of_fields {}", sample::of_fields(&Report { level, status: None }));
        for index in 0..6 {
            let status = Some(sample::status_of(index));
            println!("of_fields {}", sample::of_fields(&Report { level, status }));
        }
    }
    println!("flags {} {}", sample::flags(&levels), sample::flags(&levels[1..2]));
    println!("of_an_index {}", sample::of_an_index(&levels[1..], &[1, 2, 3, 4, 5, 6, 7, 8, 9, 50]));
    for first in 0..3 {
        for second in 0..3 {
            println!("of_colors {}", sample::of_colors(sample::color_of(first), sample::color_of(second)));
        }
    }
    for brackets in [Brackets::Round(), Brackets::Curly {}, Brackets::Missing] {
        println!("of_brackets {}", sample::of_brackets(brackets));
    }
}
