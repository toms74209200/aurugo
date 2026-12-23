trait Area {
    fn area(&self) -> u32;
}

struct Square {
    side: u32,
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

fn square(side: u32) -> impl Area {
    Square { side }
}
