struct Point {
    x: u8,
}

trait Size {
    fn size(&self) -> u8;
}

fn f(a: u8, _: impl Size) -> u8 {
    a
}
