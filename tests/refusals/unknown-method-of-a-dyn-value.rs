trait Area {
    fn area(&self) -> u32;
}

fn f(a: &dyn Area) -> u32 {
    a.size()
}
