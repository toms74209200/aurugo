mod sample;

use sample::{Area, Framed, Link, Pair, Square, Stack, Tree};

fn show(tree: &Tree<Vec<u8>>) -> String {
    match tree {
        Tree::Leaf => "leaf".to_string(),
        Tree::Node(value, children) => {
            let children: Vec<String> = children.iter().map(show).collect();
            format!("{} of ({})", value.len(), children.join(" "))
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| ()));
    let pair = Pair::new(200u8, 50u8);
    println!("{}", pair.sum());
    let wide = Pair::new(200u8, 100u8);
    println!("{}", std::panic::catch_unwind(|| wide.sum()).is_err());
    println!("{}", pair.swapped().with_first("a").second);

    let owned = Pair::new(vec![1u8, 2], "x");
    let mut doubled = owned.doubled();
    doubled.first[0] = 9;
    println!("{} {} {}", owned.first[0], doubled.first[0], doubled.second[0]);

    let mut stack = sample::lines();
    println!("{} {}", stack.has(&vec![3]), stack.has(&vec![4]));
    let twice = stack.pushed_twice(&vec![7, 8]);
    println!("{} {}", stack.len(), twice.len());
    println!("{} {}", sample::longest(&stack, sample::lines()), sample::longest(&twice, sample::lines()));
    println!("{} {}", stack.push(vec![9]), sample::longest(&stack, sample::lines()));
    for _ in 0..4 {
        println!("{:?}", stack.pop().map(|line| line.len()));
    }
    let mut numbers = Stack::new();
    println!("{:?}", numbers.largest());
    for number in [-3i8, 5, 4] {
        numbers.push(number);
    }
    println!("{:?}", numbers.largest());

    println!("{}", sample::by_pair(1, "b"));
    println!("{}", sample::by_pair(2, "b"));

    let last = Link { value: vec![3u8], next: None };
    let first = Link { value: vec![1u8, 2], next: Some(&last) };
    let mut values = first.values();
    values[1][0] = 0;
    println!("{} {} {}", values.len(), values[1][0], last.value[0]);

    println!("{}", sample::in_two_frames(3, 2).area());
    println!("{}", sample::in_two_frames(0, 0).is_empty());
    let frame = Framed { inside: Square { side: 2 }, border: 1 };
    println!("{}", sample::total(&frame.clone(), &frame));

    for pair in sample::marked(&["a", "b", "a"], &"a") {
        println!("{} {}", pair.first, pair.second);
    }
    for pair in sample::marked(&[vec![1u8], vec![]], &vec![1]) {
        println!("{} {}", pair.first.len(), pair.second);
    }

    let tree = sample::grown(vec![4, 5]);
    println!("{} {}", show(&tree), tree.count());
    println!("{:?} {:?}", tree.value().map(|value| value.len()), Tree::<u8>::Leaf.value());
    println!("{}", sample::same_trees(&tree, &sample::grown(vec![4, 5])));
    println!("{}", sample::same_trees(&tree, &sample::grown(vec![4, 6])));

    let mut nested = sample::nested(6);
    nested.first.second[0] = 1;
    println!("{} {}", nested.first.second[0], nested.second.first[0]);
}
