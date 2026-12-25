trait Area {
    fn area(&self) -> u8;
}

struct Square {}

impl Area for Square {
    fn area(&self) -> u8 {
        1
    }
}

fn scaled<T>(by: T, of: impl Area) -> (T, u8) {
    (by, of.area())
}

fn area() -> u8 {
    scaled::<u8, Square>(2, Square {}).1
}
