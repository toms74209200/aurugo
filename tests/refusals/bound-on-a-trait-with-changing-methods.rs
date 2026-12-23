trait Count {
    fn count(&mut self) -> u8;
}

fn counted<T: Count>(value: T) -> bool {
    true
}
