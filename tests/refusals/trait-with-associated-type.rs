trait Source {
    type Item;

    fn next(&mut self) -> Self::Item;
}
