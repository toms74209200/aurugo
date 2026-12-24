use std::ops::Add;

fn twice<T: Add<Output = T> + Copy>(a: T) -> T {
    a + a
}

fn more(a: f64) -> f64 {
    twice(a)
}
