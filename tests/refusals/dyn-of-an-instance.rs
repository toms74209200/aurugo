trait Area {
    fn area(&self) -> u32;
}

struct Pair<T> {
    first: T,
    second: T,
}

impl Area for Pair<u32> {
    fn area(&self) -> u32 {
        self.first * self.second
    }
}

fn area(first: u32, second: u32) -> Box<dyn Area> {
    Box::new(Pair { first, second })
}
