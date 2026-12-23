mod sample;

fn main() {
    for a in ["", "a", "é値"] {
        println!("from_each_kind {a} {:?}", sample::from_each_kind(a, &a.to_string(), a.to_string()));
    }
}
