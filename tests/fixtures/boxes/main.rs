mod sample;

fn main() {
    let functions: [(&str, fn(i32) -> String); 8] = [
        ("operators", sample::operators),
        ("ratios", sample::ratios),
        ("moves", sample::moves),
        ("copies", sample::copies),
        ("conversions", sample::conversions),
        ("in_collections", sample::in_collections),
        ("defaults", sample::defaults),
        ("known_later", sample::known_later),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
        match sample::question(a) {
            Ok(value) => println!("question {value}"),
            Err(error) => println!("question {error}"),
        }
    }
}
