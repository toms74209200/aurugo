use std::ops::Add;

fn common<T: Add<Output = T> + std::ops::BitAnd<Output = T>>(a: T, b: T) -> T {
    a & b
}
