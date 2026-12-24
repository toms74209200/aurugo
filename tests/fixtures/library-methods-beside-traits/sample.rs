#[derive(Clone)]
pub struct Boxed<T> {
    value: T,
}

pub struct Tag(u32);

pub trait Counted {
    fn clone(&self) -> u32;
    fn into(self) -> u32;
}

impl Counted for Boxed<u8> {
    fn clone(&self) -> u32 {
        self.value as u32 + 100
    }

    fn into(self) -> u32 {
        self.value as u32 + 200
    }
}

impl From<Boxed<u32>> for Tag {
    fn from(boxed: Boxed<u32>) -> Tag {
        Tag(boxed.value + 1)
    }
}

pub fn cloned_by_the_library(value: u32) -> u32 {
    let boxed = Boxed { value };
    let copy = boxed.clone();
    copy.value + boxed.value
}

pub fn cloned_by_the_trait(value: u32) -> u32 {
    let boxed = Boxed { value: value as u8 };
    Counted::clone(&boxed)
}

pub fn converted_by_the_library(value: u32) -> u32 {
    let tag: Tag = Boxed { value }.into();
    tag.0
}

pub fn converted_by_the_trait(value: u32) -> u32 {
    Counted::into(Boxed { value: value as u8 })
}
