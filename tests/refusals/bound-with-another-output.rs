use std::ops::Add;

fn length<T: Add<Output = usize>>(a: T, b: T) -> usize {
    a + b
}
