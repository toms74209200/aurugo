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
fn sizes(mut entry: Entry) {
    let mut size = || {
        entry.reads += 1;
        entry.name.text.len()
    };
    for _ in 0..2 {
        size();
        let mut set = || entry.name.set("b");
        set();
    }
}
