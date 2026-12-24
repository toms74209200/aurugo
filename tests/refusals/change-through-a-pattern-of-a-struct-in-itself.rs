struct Link {
    next: Option<&'static Node>,
    length: u8,
}

struct Node {
    link: Link,
}

fn grow(a: &mut Node) {
    let Node { link } = a;
    link.length += 1;
}
