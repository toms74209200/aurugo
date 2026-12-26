mod sample;

fn main() {
    let (text, inside) = ("text".to_string(), Box::new(6));
    let items = vec![1, 2, 3];
    for c in [true, false] {
        println!("{}", sample::of_the_issue(c, "d"));
        println!("{} {}", sample::numbers(c, &1, &2), sample::numbers(c, &101, &2));
        println!("{}", sample::coerced(c, &text, &inside, &items));
        println!("{}", sample::objects(c));
        println!("{}", sample::of_types(c, &text, &8));
        println!("{}", sample::inside(c, &text, &8));
        println!("{}", sample::by_closures(c, &text, &8));
        println!("{}", sample::of_arguments(c, &text, &8));
        let (held, inside) = (sample::Held { value: 2 }, Box::new(sample::Held { value: 3 }));
        println!("{}", sample::structs(c, &held, &inside));
    }
}
