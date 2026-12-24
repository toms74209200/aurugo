mod sample;

fn main() {
    let functions: [(&str, fn(u32) -> u32); 4] = [
        ("behind_a_reference", sample::behind_a_reference),
        ("by_reference", sample::by_reference),
        ("boxed", sample::boxed),
        ("in_a_loop", sample::in_a_loop),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
