mod sample;

fn main() {
    sample::arguments();
    sample::options();
    sample::assignments();
    sample::generic_assignments();
    sample::assignments_of_types_known_later();
    sample::results();
    sample::borrows();
    sample::conditions();
    sample::boxed_receivers(&(0..12).collect::<Vec<_>>(), &vec![40, 50, 60]);
    sample::receivers("abcdefghij", &vec![1, 2, 3], &vec![4, 5, 6]);
}
