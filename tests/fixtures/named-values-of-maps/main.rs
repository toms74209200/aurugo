mod sample;

use std::collections::HashMap;

fn main() {
    sample::words("a b a c b b a");
    sample::keys();
    sample::keys_behind_boxes();
    sample::keys_in_shared_storage();
    sample::made_and_removed();
    sample::parts();
    sample::shared_storage();
    let mut map = HashMap::from([(1, 11)]);
    for _ in 0..5 {
        println!("{} {} {}", sample::found(&mut map, 1), map[&1], map[&2]);
    }
    sample::emptied();
    sample::patterns();
    sample::passed();
    sample::closures(|value| *value *= 3);
    sample::exits();
    sample::fields();
}
