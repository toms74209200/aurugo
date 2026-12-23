struct Counter {
    turns: u8,
}

fn counter() -> Counter {
    Counter { turns: 0 }
}

fn f() {
    counter().turns += 1;
}
