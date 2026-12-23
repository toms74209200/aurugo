trait Count {
    fn count(&self) -> usize;
}

struct Values<T> {
    values: Vec<T>,
}

impl<T: Clone> Count for Values<T> {
    fn count(&self) -> usize {
        let mut values = self.values.clone();
        values.clear();
        values.len()
    }
}
