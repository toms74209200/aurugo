mod sample;

use sample::{Desk, Group, Square, Tally};

fn main() {
    let functions: [(&str, fn(u32) -> u32); 5] = [
        ("areas", sample::areas),
        ("pushed", sample::pushed),
        ("copied", sample::copied),
        ("replaced", sample::replaced),
        ("made", |a| sample::made(a).doubled()),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
        println!("counted {}", sample::counted(a, a + 1));
        println!("elements {}", sample::elements(a, a as usize % 2));
        println!("nested {}", sample::nested((0..a).collect()));
        println!("of_two {}", sample::of_two(a, 20));
        match sample::question(a) {
            Ok(count) => println!("question {count}"),
            Err(error) => println!("question {error}"),
        }
        let mut desk = Desk::new(Box::new(Tally { total: a }));
        desk.use_it(a);
        println!("desk {} {}", desk.counter().count(), desk.used);
        let group = Group {
            shapes: vec![sample::made(a)],
            first: Some(Box::new(Square { side: a })),
        };
        println!("group {}", sample::Shape::area(&group));
    }
}
