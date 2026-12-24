trait Weigh {
    fn weigh(&self) -> u32;
}

struct Crate<T> {
    content: Vec<T>,
}

impl<T: Copy> Crate<T> {
    fn weigh(&self) -> u32 {
        self.content.len() as u32
    }
}

impl Weigh for Crate<String> {
    fn weigh(&self) -> u32 {
        100
    }
}

pub fn weighed(number: u32) -> u32 {
    let mut open = Crate {
        content: Vec::new(),
    };
    let empty = open.weigh();
    open.content.push(number);
    empty + open.weigh()
}
