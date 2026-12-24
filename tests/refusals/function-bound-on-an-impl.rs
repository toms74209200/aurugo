struct Rule<F> {
    holds: F,
}
impl<F: Fn(u8) -> bool> Rule<F> {
    fn check(&self, a: u8) -> bool {
        (self.holds)(a)
    }
}
