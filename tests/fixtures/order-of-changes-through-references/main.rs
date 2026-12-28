mod sample;

fn main() {
    sample::arguments();
    sample::options();
    sample::assignments();
    sample::results();
    sample::borrows();
    sample::conditions();
    sample::receivers("abcdefghij", &vec![1, 2, 3], &vec![4, 5, 6]);
}
