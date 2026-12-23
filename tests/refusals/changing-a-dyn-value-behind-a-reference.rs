trait Count {
    fn add(&mut self);
}

struct Desk {
    counter: Box<dyn Count>,
}

fn f(desk: &Desk) {
    desk.counter.add();
}
