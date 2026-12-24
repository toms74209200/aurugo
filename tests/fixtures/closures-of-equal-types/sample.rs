struct Label {
    text: &'static str,
    reads: usize,
}
impl Label {
    fn set(&mut self, text: &'static str) {
        self.text = text;
    }
}
fn call(mut change: impl FnMut()) {
    change();
}
fn arguments() {
    let mut count = 0;
    call(|| count += 1);
    count = 5;
    call(|| count += 1);
    println!("{count}");
    let mut label = Label {
        text: "a",
        reads: 0,
    };
    call(|| label.reads += 1);
    label.set("bbb");
    call(|| label.reads += 1);
    println!("{} {}", label.text, label.reads);
}
fn locals() {
    let mut count = 0;
    let mut increase = || count += 1;
    increase();
    count = 5;
    let show = || println!("shown");
    show();
    println!("{count}");
    let mut label = Label {
        text: "a",
        reads: 0,
    };
    let mut read = || label.reads += 1;
    read();
    label.set("bbb");
    let mut read = || label.reads += 1;
    read();
    println!("{} {}", label.text, label.reads);
}
fn captured_by_others() {
    let mut label = Label {
        text: "a",
        reads: 0,
    };
    let mut read = || label.reads += 1;
    let mut again = || read();
    again();
    label.set("bbb");
    println!("{} {}", label.text, label.reads);
    let mut count = 0;
    let mut add = |by: usize| {
        count += by;
        count
    };
    let mut twice = || add(2);
    println!("{}", twice());
    count = 7;
    println!("{count}");
    let mut text = "a";
    let size = || println!("{}", text.len());
    let first = || size();
    let second = || first();
    text = "bbb";
    let other = || println!("{}", text.len());
    second();
    other();
}
pub fn run() {
    arguments();
    locals();
    captured_by_others();
}
