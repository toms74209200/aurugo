mod sample;

fn main() {
    let functions: [(&str, fn(i32) -> String); 16] = [
        ("assigned", sample::assigned),
        ("keys", sample::keys),
        ("entries", sample::entries),
        ("changed_by_calls", sample::changed_by_calls),
        ("moved", sample::moved),
        ("moved_by_functions", sample::moved_by_functions),
        ("short_circuits", sample::short_circuits),
        ("elements", sample::elements),
        ("parameters", sample::parameters),
        ("lent", sample::lent),
        ("lent_values", sample::lent_values),
        ("patterns", sample::patterns),
        ("loops", sample::loops),
        ("updates", sample::updates),
        ("texts", sample::texts),
        ("unchanged", sample::unchanged),
    ];
    for a in 0..4 {
        for (name, function) in functions {
            println!("{name} {}", function(a));
        }
    }
}
