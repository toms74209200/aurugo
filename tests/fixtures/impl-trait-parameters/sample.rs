pub trait Area {
    fn area(&self) -> u32;
}

pub struct Square {
    pub side: u32,
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

impl Square {
    pub fn fits_in(&self, other: &impl Area) -> bool {
        self.area() < other.area()
    }

    pub fn around(inside: impl Area) -> Square {
        Square {
            side: inside.area(),
        }
    }
}

pub fn total<'a>(first: &'a impl Area, second: impl Area) -> u32 {
    first.area() + second.area()
}

pub fn repeated<N: Copy>(value: impl Clone, number: N) -> Vec<N> {
    let copies = vec![value; 3];
    vec![number; copies.len()]
}

pub fn is_between(value: &impl Ord, low: u8, high: u8) -> bool {
    value == value && low < high
}

pub fn calls() -> u32 {
    let square = Square { side: 2 };
    let around = Square::around(Square { side: 1 });
    let fits = around.fits_in(&square);
    let is_between = is_between(&3u64, 1, 2);
    let numbers = repeated(vec![1u8], 7u32);
    if fits && is_between {
        total(&square, around) + numbers[2]
    } else {
        0
    }
}
