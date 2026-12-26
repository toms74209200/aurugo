trait Limited {
    const LARGEST: u8;
}

struct Point;

impl Limited for Point {
    const LARGEST: u8 = 9;
}
