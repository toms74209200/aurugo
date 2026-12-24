struct Name {
    text: &'static str,
}
impl Name {
    fn set(&mut self, text: &'static str) {
        self.text = text;
    }
}
struct Entry {
    name: Name,
    reads: usize,
}
fn later(mut size: impl FnMut() -> usize, a: usize) -> usize {
    size() + a
}
fn total(mut entry: Entry) -> usize {
    later(
        || {
            entry.reads += 1;
            entry.name.text.len()
        },
        {
            entry.name.text = "b";
            1
        },
    )
}
