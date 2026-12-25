mod sample;

fn main() {
    let (values, others) = ([1, 2, 3, 4, 5, 6], [10, 20, 30, 40, 50, 60]);
    println!("{}", sample::next_then_loop(values.to_vec()));
    println!("{}", sample::never_asked(&values));
    println!("{}", sample::subject_of_a_match(&values));
    println!("{}", sample::conditions(&values));
    println!("{}", sample::conditions(&values[..5]));
    println!("{}", sample::operands(&values));
    println!("{}", sample::nested(&[1, 3, 2, 5, 4, 6]));
    println!("{}", sample::through_a_reference(&values));
    println!("{}", sample::chosen(&values, &others, true));
    println!("{}", sample::chosen(&values, &others, false));
    println!("{}", sample::captured(&values, &others));
    println!("{}", sample::replaced_reference(&values));
    println!("{}", sample::replaced_beside_several_closures(&values));
    println!("{}", sample::replaced_in_a_loop(&values));
    println!("{}", sample::names(values.to_vec()));
    let mut counter = sample::Counter::new(1);
    println!("{}", counter.next().unwrap());
    println!("{}", counter.map(|count| count * 10));
}
