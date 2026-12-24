trait Weigh {
    fn weigh(&self) -> u32;
}

struct Label;

struct Crate<T> {
    content: T,
}

impl<T: Send> Crate<T> {
    fn weigh(&self) -> u32 {
        1
    }
}

impl<T> Weigh for Crate<T> {
    fn weigh(&self) -> u32 {
        2
    }
}

pub fn weighed() -> u32 {
    Crate { content: Label }.weigh()
}
