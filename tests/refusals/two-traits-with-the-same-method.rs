trait Walk {
    fn go(&self) -> u8;
}

trait Swim {
    fn go(&self) -> u8;
}

struct Duck {
    speed: u8,
}

impl Walk for Duck {
    fn go(&self) -> u8 {
        self.speed
    }
}

impl Swim for Duck {
    fn go(&self) -> u8 {
        self.speed * 2
    }
}
