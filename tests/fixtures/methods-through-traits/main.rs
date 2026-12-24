mod sample;

fn main() {
    let functions: [(&str, fn(u32) -> u32); 4] = [
        ("areas", sample::areas),
        ("changed_in_order", sample::changed_in_order),
        ("passed", sample::passed),
        ("ends", sample::ends),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
