mod sample;

fn main() {
    let functions: [(&str, fn(i32) -> String); 6] = [
        ("references", sample::references),
        ("order", sample::order),
        ("moved_while_changed", sample::moved_while_changed),
        ("closures", sample::closures),
        ("places", sample::places),
        ("states", sample::states),
    ];
    for a in 0..6 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
