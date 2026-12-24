trait Counter {
    fn turn(&mut self);
}

fn twice(a: &mut dyn Counter) {
    a.turn();
}
