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

fn area_of(shape: Box<dyn Area>) -> u32 {
    shape.area()
}

fn total(square: Square) -> u32 {
    let mut before = None;
    let mut total = 0;
    for _ in 0..2 {
        match before {
            Some(shape) => total += area_of(Box::new(shape)),
            None => {}
        }
        before = Some(square.clone());
    }
    total
}
