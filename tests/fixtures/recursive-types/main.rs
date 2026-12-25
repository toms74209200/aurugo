mod sample;

fn main() {
    let functions: [(&str, fn(i32) -> String); 6] = [
        ("exprs", sample::exprs),
        ("lists", sample::lists),
        ("trees", sample::trees),
        ("folders", sample::folders),
        ("blocks", sample::blocks),
        ("scopes", sample::scopes),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
    let deep = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(|| println!("deep {}", sample::deep(100_000)));
    deep.unwrap().join().unwrap();
}
