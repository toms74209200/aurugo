trait Area {
    fn area(&self) -> u32;
}

#[derive(Clone)]
struct Square {
    side: u32,
}

impl Area for Square {
    fn area(&self) -> u32 {
        self.side * self.side
    }
}

fn total(square: Square) -> u32 {
    let mut before = None;
    let mut total = 0;
    for _ in 0..2 {
        match before {
            Some(shape) => total += Area::area(&shape),
            None => {}
        }
        before = Some(square.clone());
    }
    total
}
