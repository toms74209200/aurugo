trait Named {
    fn name(&self) -> u8;
}

trait Greeting: Named {
    fn greet(&self) -> u8;
}
