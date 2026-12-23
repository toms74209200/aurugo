fn is_same<T: PartialEq>(first: &T, second: &T) -> bool {
    first == second
}

fn repeats(items: &Vec<u8>) -> bool {
    let mut before = None;
    let mut found = false;
    for item in items {
        match before {
            Some(last) => found = is_same(&last, &last),
            None => {}
        }
        before = Some(item);
    }
    found
}
