struct Giver;
impl Giver {
    fn give<F: FnMut() -> u8>(&self, next: F) -> F {
        next
    }
}
fn twice(mut next: impl FnMut() -> u8) -> u8 {
    next() + next()
}
fn sum(mut count: u8) -> u8 {
    let next = Giver.give(move || {
        count += 1;
        count
    });
    twice(next) + twice(next)
}
