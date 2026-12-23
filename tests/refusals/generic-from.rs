struct Count {
    count: usize,
}

impl<T> From<Vec<T>> for Count {
    fn from(values: Vec<T>) -> Self {
        Count {
            count: values.len(),
        }
    }
}
