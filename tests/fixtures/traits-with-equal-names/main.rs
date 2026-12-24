mod sample;

fn main() {
    let functions: [(&str, fn(u32) -> u32); 7] = [
        ("of_a_struct", sample::of_a_struct),
        ("of_an_enum", sample::of_an_enum),
        ("of_bounds", sample::of_bounds),
        ("first_by_value", sample::first_by_value),
        ("first_by_change", sample::first_by_change),
        ("first_in_scope", sample::first_in_scope),
        ("of_instances", sample::of_instances),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
