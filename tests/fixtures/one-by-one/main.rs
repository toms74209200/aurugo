mod part_first;
mod part_second;

use part_first::Tree;
use part_second::Chain;

const LEAF: Tree = Tree {
    value: 5,
    left: None,
};

fn main() {
    for a in [0, 3] {
        println!("next {:?}", part_first::next(a));
        println!("twice {}", part_first::twice(a));
        println!("checked {:?}", part_second::checked(a));
    }
    let tree = Tree {
        value: 4,
        left: Some(&LEAF),
    };
    println!("tree {} {}", tree.value, tree.left.unwrap().value);
    let chain = Chain::Link(1, &Chain::Link(2, &Chain::End));
    println!("length {}", part_second::length(&chain));
    for index in [1, 2] {
        println!("before {:?}", part_second::before(&[1, 9], index));
    }
}
