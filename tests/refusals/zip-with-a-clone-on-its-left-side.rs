struct Name(String);

impl Clone for Name {
    fn clone(&self) -> Name {
        println!("clone {}", self.0);
        Name(self.0.clone())
    }
}

#[derive(Clone)]
struct Badge {
    name: Option<Name>,
}

fn first(badges: &[Badge], numbers: &[u8]) -> Vec<(Badge, u8)> {
    let numbers = numbers.iter().copied().take(3);
    badges.iter().cloned().zip(numbers).collect()
}
