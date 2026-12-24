struct Counter {
    turns: u8,
}

fn same(a: &mut Counter) -> &mut Counter {
    a
}

fn f(a: &mut Counter) {
    let turns = &mut same(a).turns;
    *turns += 1;
}
