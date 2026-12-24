struct Counter {
    turns: u8,
}

impl Counter {
    fn turns(&mut self) -> &mut u8 {
        &mut self.turns
    }
}

fn f(a: &mut Counter) -> u8 {
    let mut b = 0;
    (*a.turns(), b) = (1, 2);
    b
}
