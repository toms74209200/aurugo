mod sample;

fn main() {
    let texts = ["", "a", "é値"];
    for (i, a) in texts.into_iter().enumerate() {
        println!("length {i} {}", sample::length(a));
        println!("is_empty {i} {}", sample::is_empty(a));
        println!("owned {i} {}", sample::owned(a) == a);
        println!("of_string {i} {}", sample::of_string(a.to_string()));
        println!("of_borrowed_string {i} {}", sample::of_borrowed_string(&a.to_string()));
        println!("of_element {i} {}", sample::of_element(&texts, i));
    }
    println!("of_element 3 {}", sample::of_element(&texts, 3));
}
