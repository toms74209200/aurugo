use std::borrow::Cow;

fn joined(a: Vec<Cow<str>>) -> String {
    a.into_iter().collect()
}
