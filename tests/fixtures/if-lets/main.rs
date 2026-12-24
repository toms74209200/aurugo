mod sample;

static ONE: sample::Node = sample::Node { value: 1, next: None };
static TWO: sample::Node = sample::Node { value: 2, next: Some(&ONE) };

fn main() {
    sample::of_options();
    sample::of_numbers();
    sample::of_results();
    sample::of_shapes();
    sample::of_nodes(&ONE, &TWO);
}
