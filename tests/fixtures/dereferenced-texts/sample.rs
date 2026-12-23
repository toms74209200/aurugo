pub fn length(a: &str) -> usize {
    (*a).len()
}

pub fn is_empty(a: &str) -> bool {
    (*a).is_empty()
}

pub fn owned(a: &str) -> String {
    (*a).to_string()
}

pub fn of_string(a: String) -> usize {
    (*a).len()
}

pub fn of_borrowed_string(a: &String) -> usize {
    (*a).len() + (**a).len()
}

pub fn of_element(a: &[&str], b: usize) -> usize {
    match a.get(b) {
        Some(c) => (*c).len() * 10 + (**c).len(),
        None => 0,
    }
}
