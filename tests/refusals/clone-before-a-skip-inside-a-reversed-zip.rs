struct Name {
    letters: String,
}

impl Clone for Name {
    fn clone(&self) -> Self {
        println!("clones {}", self.letters);
        let letters = self.letters.clone();
        Name { letters }
    }
}

fn from_the_end(names: &[Name], values: &[i32]) {
    let others = names.iter().cloned().skip(1);
    for (value, name) in values.iter().zip(others).rev() {
        println!("{value} {}", name.letters);
    }
}
