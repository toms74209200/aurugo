use std::fmt::Debug;

trait Show {
    fn show(&self);
}

struct Shown<T>(T);

impl<T: Debug> Show for Shown<T> {
    fn show(&self) {
        println!("{:?}", self.0);
    }
}
