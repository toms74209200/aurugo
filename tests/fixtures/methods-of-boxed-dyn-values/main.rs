mod sample;

fn main() {
    let functions: [(&str, fn(i32) -> String); 2] = [
        ("lookups", sample::lookups),
        ("conversions", sample::conversions),
    ];
    for a in 0..6 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
