mod sample;

fn main() {
    println!("sum_of_literals {}", sample::sum_of_literals());
    for a in [0, 1, 2, 100, 198, 199, 200, 201, 1000] {
        println!(
            "ladder {a} {} {}",
            sample::ladder(a),
            sample::sum_in_calls_in_ladder(a)
        );
    }
}
