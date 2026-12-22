struct List {
    first: u8,
    rest: Rest,
}

struct Rest {
    list: &'static List,
}
