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

fn area_of(shape: &dyn Area) -> u32 {
    shape.area()
}

fn total(square: Square) -> u32 {
    let mut squares = Vec::new();
    let mut total = 0;
    for _ in 0..2 {
        match squares.get(0) {
            Some(shape) => total += area_of(shape),
            None => {}
        }
        squares.push(square.clone());
    }
    total
}
