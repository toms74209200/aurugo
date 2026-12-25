trait Count {
    fn count(&mut self);
}

fn change(counter: &mut Box<dyn Count>) {
    counter.as_mut().count();
}
