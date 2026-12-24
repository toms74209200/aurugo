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
fn size(mut entry: Entry) -> usize {
    let mut size = || {
        entry.reads += 1;
        entry.name.text.len()
    };
    entry.name.set("b");
    size()
}
