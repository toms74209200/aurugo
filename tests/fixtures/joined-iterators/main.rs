mod sample;

fn main() {
    let values = [1, 2, 3, 4, 5];
    let names = || vec!["one".to_string(), "two".to_string(), "three".to_string()];
    sample::numbered(&values, sample::Shelf::new().take(2));
    sample::numbered(&[], vec![]);
    sample::numbered_with_changes(vec![5, 6, 7, 8]);
    println!("{}", sample::indexes(&values));
    println!("{}", sample::numbers_kept(&[5, 60, 70, 80]));
    sample::numbered_text("aé b\nc d\n\ne");
    sample::limits(&[7, 8]);
    sample::asked_again(&values);
    sample::shared_source(&values, &[10, 20, 30, 40]);
    sample::pairs(&values, names(), "xÿz");
    sample::chains(&[1, 2], vec![3], sample::Shelf::new().take(1));
    sample::order(&values);
    sample::held(&1, &2, &values);
    sample::ended(&[5, 2, 0], &values);
    let shelf = sample::Shelf::new();
    println!("{:?} {}", shelf.heaviest(), shelf.rising());
    println!("{} {}", shelf.take(2).len(), shelf.zip("name"));
}
