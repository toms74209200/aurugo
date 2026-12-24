use std::collections::HashMap;

#[derive(PartialEq, Eq, Hash)]
struct Name {
    text: String,
}

impl Clone for Name {
    fn clone(&self) -> Self {
        Name { text: String::new() }
    }
}

fn copied(ages: &HashMap<Name, u8>) -> HashMap<Name, u8> {
    ages.clone()
}
