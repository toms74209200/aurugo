pub trait Copied {
    fn clone(&self) -> i32;
    fn into(&self) -> i32;
    fn try_into(&self) -> i32;
    fn to_owned(&self) -> i32;
    fn clone_from(&self) -> i32;
    fn grow(&mut self) -> i32;
}

pub struct Small {
    pub size: i32,
}

impl Copied for Small {
    fn clone(&self) -> i32 {
        self.size + 1
    }
    fn into(&self) -> i32 {
        self.size + 2
    }
    fn try_into(&self) -> i32 {
        self.size + 3
    }
    fn to_owned(&self) -> i32 {
        self.size + 4
    }
    fn clone_from(&self) -> i32 {
        self.size + 5
    }
    fn grow(&mut self) -> i32 {
        self.size += 100;
        self.size
    }
}

#[derive(Clone)]
pub struct Large {
    pub size: Box<i32>,
    pub inside: Option<Box<Large>>,
}

impl Copied for Large {
    fn clone(&self) -> i32 {
        *self.size * 10
    }
    fn into(&self) -> i32 {
        *self.size * 20
    }
    fn try_into(&self) -> i32 {
        *self.size * 30
    }
    fn to_owned(&self) -> i32 {
        *self.size * 40
    }
    fn clone_from(&self) -> i32 {
        *self.size * 50
    }
    fn grow(&mut self) -> i32 {
        *self.size += 1;
        match &mut self.inside {
            Some(inside) => inside.grow(),
            None => *self.size,
        }
    }
}

fn of_reference(value: &dyn Copied) -> i32 {
    value.clone() + value.into() * 2 + value.try_into() * 3 + value.to_owned() * 5 + value.clone_from() * 7
}

fn of_box(value: Box<dyn Copied>) -> i32 {
    value.clone() + value.to_owned() * 5 + value.clone_from() * 7 + value.as_ref().into()
}

fn of_mutable(value: &mut Box<dyn Copied>) -> i32 {
    value.clone() + value.grow() + (**value).to_owned() + (*value).grow()
}

fn of_reference_to_box(value: &Box<dyn Copied>) -> i32 {
    let same = value.clone();
    let also: &Box<dyn Copied> = same.clone();
    let direct = (*value).clone() + (**value).into();
    direct + of_reference(&**also) + of_reference(same.as_ref()) + of_reference(value.to_owned().as_ref())
}

fn of_struct(value: Box<Large>) -> i32 {
    let mut copy = value.clone();
    copy.grow();
    *value.size * 1000 + *copy.size
}

fn small_box(size: i32) -> Box<dyn Copied> {
    Box::new(Small { size })
}

fn large_box(size: i32) -> Box<Large> {
    let inside = Box::new(Large { size: Box::new(size * 2), inside: None });
    Box::new(Large { size: Box::new(size), inside: Some(inside) })
}

pub fn lookups(a: i32) -> String {
    let b = small_box(a);
    let mut c: Box<dyn Copied> = large_box(a);
    let first = of_reference_to_box(&b);
    let second = of_mutable(&mut c);
    let third = of_reference(&Small { size: a }) + of_reference(&*large_box(a));
    format!("{first} {second} {third} {} {} {}", of_box(b), of_box(c), of_struct(large_box(a)))
}

fn chosen(a: i32) -> Box<dyn Copied> {
    let known = large_box(a);
    match a % 3 {
        0 => known,
        1 => Box::new(Small { size: a }),
        _ => {
            let other = Box::new(Small { size: -a });
            other
        }
    }
}

fn first_of(a: i32, value: Box<Large>) -> Option<Box<dyn Copied>> {
    if a > 2 {
        return Some(value);
    }
    None
}

pub fn conversions(a: i32) -> String {
    let mut nested = Box::new(chosen(a));
    let grown = nested.grow() + nested.grow();
    let mut values: Vec<Box<dyn Copied>> = vec![large_box(a), Box::new(Small { size: 1 }), *nested];
    values.push(chosen(a + 1));
    values[0].grow();
    values[1] = chosen(a + 2);
    let mut sum = grown;
    for value in &values {
        sum = sum * 3 + (**value).clone_from();
    }
    let boxed_later = |value| {
        let known = Box::new(value);
        let shared: Box<dyn Copied> = known;
        shared.to_owned()
    };
    let found = match first_of(a, large_box(4)) {
        Some(value) => value.to_owned(),
        None => boxed_later(Small { size: a }),
    };
    format!("{sum} {found}")
}
