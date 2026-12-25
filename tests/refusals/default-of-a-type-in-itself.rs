#[derive(Default)]
struct Ring {
    next: Box<Ring>,
}

fn ring() -> Ring {
    Ring::default()
}
