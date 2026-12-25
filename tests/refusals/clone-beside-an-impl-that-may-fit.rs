#[derive(Clone)]
struct Pair<T> {
    value: T,
}

trait Counted {
    fn clone(&self) -> u8;
}

impl Counted for Pair<u8> {
    fn clone(&self) -> u8 {
        self.value
    }
}

fn copied() {
    let pair = Pair { value: 1 };
    pair.clone();
}
