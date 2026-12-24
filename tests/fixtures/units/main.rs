mod sample;

use sample::{Failure, Run};

fn main() {
    sample::nothing();
    sample::declared();
    sample::written(1);
    sample::id(());
    for a in [0, 1, 2, 3, 100, 101] {
        println!("checked {}", sample::matched(&sample::checked(a)));
        println!("both {}", sample::matched(&sample::both(1, a)));
        println!("both {}", sample::matched(&sample::both(a, 0)));
        println!("present {}", sample::present(a).is_some());
        println!("values {}", sample::values(a).0);
        sample::arms(a);
        sample::returned(a);
        println!("branches {}", sample::branches(a).is_some());
        sample::left(a);
        let (first, (), last) = sample::in_order(a);
        println!("in_order {first} {last}");
        sample::last_error(a);
        let marked = sample::new_marked(a);
        marked.run();
        sample::passed(marked.mark);
        println!("new_marked {}", marked.n);
    }
    for list in [vec![], vec![1, 2], vec![1, 0, 101], vec![101, 0]] {
        match sample::all(&list) {
            Ok(a) => println!("all {a}"),
            Err(Failure::Empty) => println!("all empty"),
            Err(Failure::Large(a)) => println!("all large {a}"),
        }
    }
    println!("each {}", sample::each(vec![(), ()]));
    for a in [Some(()), None] {
        println!("try_unit {}", sample::try_unit(a).is_some());
    }
    println!("deep {}", sample::deep(Ok(())).unwrap().len());
    println!("deep {}", sample::deep(Err(Failure::Empty)).is_err());
    for a in [Some(()), None] {
        for b in [Ok(()), Err(1), Err(2)] {
            let (first, second) = sample::same(a, b);
            println!("same {first} {second}");
        }
    }
    let (n, first) = sample::blocks_with_variables(3);
    println!("blocks_with_variables {n} {}", first == Some(()));
}
