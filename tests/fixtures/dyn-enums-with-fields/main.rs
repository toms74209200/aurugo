mod sample;

fn main() {
    let functions: [(&str, fn(u32) -> u32); 5] = [
        ("areas", sample::areas),
        ("changed_in_order", sample::changed_in_order),
        ("changed_alone", sample::changed_alone),
        ("kept_in_a_vec", sample::kept_in_a_vec),
        ("passed_to_a_trait", sample::passed_to_a_trait),
    ];
    for a in 0..8 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
