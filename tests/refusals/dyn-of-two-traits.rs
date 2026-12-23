trait Area {}

fn f(a: Box<dyn Area + Send>) {}
