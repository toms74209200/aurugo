mod sample;

fn main() {
    let numbers = [3, 1, 4, 2, 4, 1];
    let names = ["bo".to_string(), "é".to_string(), "al".to_string()];
    let shapes = [
        sample::Shape::Line(2),
        sample::Shape::Dot,
        sample::Shape::Line(2),
    ];
    sample::values(&numbers, &[-7, 7, 0], "a é値 bc", &names);
    sample::values(&[], &[], "", &[]);
    sample::keys(&numbers, &[-7, 7, 0], "a é値 bc", &shapes);
    sample::keys(&[], &[], "", &[]);
    let users = [("bo", 5), ("al", 5), ("cy", 2)].map(|(name, age)| sample::User {
        name: name.to_string(),
        age,
    });
    println!("{}", sample::oldest(&users).unwrap().name);
    println!("{}", sample::oldest(&[]).is_none());
    println!("{} {}", sample::first_name(&users), sample::first_name(&[]));
    println!("{}", sample::largest_of(&names).unwrap());
    println!(
        "{}",
        sample::least_by(&users, |user| user.age).unwrap().name
    );
    println!(
        "{}",
        sample::least_by(&users, |user| user.name.len())
            .unwrap()
            .name
    );
    println!("{}", sample::moved(users.to_vec()).unwrap().name);
    for length in 0..=numbers.len() {
        sample::calls(&numbers[..length]);
        sample::borrowed(&numbers[..length]);
        for text in ["", "a", "abc", "abcdefgh"] {
            sample::ends(&numbers[..length], text);
        }
    }
    sample::nested(&[vec![3, 4], vec![9], vec![1, 7], vec![]]);
    sample::nested(&[]);
}
