mod sample;

fn main() {
    let values = [1, 2, 3, 4];
    let names = ["a".to_string(), "bcd".to_string(), "ef".to_string()];
    sample::ends(&values, "aé b\nc d\n\ne");
    sample::ends(&[], "");
    sample::clones(&[1, 2, 3].map(sample::Loud::new));
    sample::by_number(&values);
    sample::seeking(&values, &names);
    sample::left(&values);
    sample::folds(&values, &names);
    sample::folds(&[], &[]);
    sample::changes(&values);
    sample::changes(&[]);
    sample::numbers(&[0.1, 0.2, 0.3], &[0.1, 0.2, 0.3, 16777216.0], &values);
    let bag = sample::Bag::new(vec![7, 8]);
    println!("{} {}", bag.count(), bag.position(8));
    bag.show();
}
