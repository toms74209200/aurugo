mod sample;

fn main() {
    let functions: [(&str, fn(u32) -> u32); 5] = [
        ("areas", sample::areas),
        ("changed_in_order", sample::changed_in_order),
        ("set_by_a_written_type", sample::set_by_a_written_type),
        ("passed", sample::passed),
        ("ends", sample::ends),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
