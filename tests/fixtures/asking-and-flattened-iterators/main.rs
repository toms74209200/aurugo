mod sample;

use sample::Tree;

fn main() {
    let values = [1, 2, 3, 4, 1];
    let leaf = |name: &str, weight| Tree::new(name, weight, vec![]);
    let trees = vec![
        Tree::new(
            "a",
            Some(1),
            vec![
                Tree::new("b", None, vec![leaf("c", Some(3))]),
                leaf("d", Some(4)),
            ],
        ),
        leaf("e", None),
        Tree::new("f", Some(6), vec![leaf("g", None)]),
    ];
    let rows = vec![vec![1, 2, 3], vec![], vec![4, 5]];
    sample::filtered(&values, "a1b22", &trees);
    sample::filtered(&[], "", &[]);
    sample::started_and_ended(&values, vec![(1, true), (2, true), (3, false), (4, true)]);
    sample::inspected(&values);
    sample::left_after(&values, " ab b cd");
    sample::left_after(&values[..2], "12 3");
    sample::flattened(rows.clone(), &[Some(1), None, Some(5)], "one tw  x");
    sample::trees(trees);
    sample::captured(&rows, &[7, 8, 9, 10]);
    sample::given_in_turn(&values);
    sample::ended_twice(&values, "xy");
    sample::asked_after_the_end(&values, "xy");
    sample::held_by_inner(&rows, &[1], &[1, 2, 3]);
    sample::divided(&values, |value| {
        println!("divide by {value}");
        12 / value
    });
}
