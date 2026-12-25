pub trait Eat {
    fn clone(self) -> P;
    fn into(&self) -> Tag;
    fn eq(&self, other: &P) -> bool;
    fn max(&self, other: P) -> P;
}

pub trait Change {
    fn clone(&mut self) -> Q;
    fn into(&mut self) -> Tag;
    fn cmp(&mut self, other: u8) -> u8;
}

pub struct Tag(u8);

pub struct P(u8);

impl Clone for P {
    fn clone(&self) -> P {
        println!("  P by the library");
        P(self.0 + 1)
    }
}

impl PartialEq for P {
    fn eq(&self, other: &P) -> bool {
        println!("  P compared by the library");
        self.0 == other.0
    }
}

impl From<P> for Tag {
    fn from(from: P) -> Tag {
        println!("  Tag by the library");
        Tag(from.0 + 1)
    }
}

impl Eat for P {
    fn clone(self) -> P {
        println!("  P by the trait");
        P(self.0 + 100)
    }

    fn into(&self) -> Tag {
        println!("  Tag by the trait");
        Tag(self.0 + 100)
    }

    fn eq(&self, _other: &P) -> bool {
        println!("  P compared by the trait");
        false
    }

    fn max(&self, other: P) -> P {
        println!("  P chosen by the trait");
        other
    }
}

#[derive(Clone, Copy)]
pub struct Q(u8);

impl From<Q> for Tag {
    fn from(from: Q) -> Tag {
        println!("  Tag of Q by the library");
        Tag(from.0 + 1)
    }
}

impl Change for Q {
    fn clone(&mut self) -> Q {
        println!("  Q by the trait");
        self.0 += 100;
        *self
    }

    fn into(&mut self) -> Tag {
        println!("  Tag of Q by the trait");
        Tag(self.0 + 100)
    }

    fn cmp(&mut self, other: u8) -> u8 {
        println!("  Q compared by the trait");
        self.0 += other;
        self.0
    }
}

#[derive(Clone)]
pub struct Own(u8);

impl Own {
    fn clone(self) -> Own {
        println!("  Own by itself");
        Own(self.0 + 100)
    }

    fn into(&self) -> Tag {
        println!("  Tag by Own");
        Tag(self.0 + 100)
    }
}

impl From<Own> for Tag {
    fn from(from: Own) -> Tag {
        println!("  Tag of Own by the library");
        Tag(from.0 + 1)
    }
}

pub struct Raw(u8);

pub trait Take {
    fn clone(&mut self) -> u8;
}

#[derive(Clone)]
pub struct Holder<T> {
    item: T,
    n: u8,
}

impl<T> Take for Holder<T> {
    fn clone(&mut self) -> u8 {
        println!("  Holder by the trait");
        self.n += 100;
        self.n
    }
}

pub trait Shape {
    fn clone(&self) -> u8;
    fn eq(&self, other: u8) -> bool;
}

impl Shape for Raw {
    fn clone(&self) -> u8 {
        println!("  Raw by the trait");
        self.0
    }

    fn eq(&self, other: u8) -> bool {
        self.0 == other
    }
}

fn of_value(p: P) -> P {
    p.clone()
}

fn of_reference(p: &P) -> P {
    p.clone()
}

fn of_dereference(p: &Q) -> Q {
    (*p).clone()
}

fn of_borrow(p: P) -> P {
    (&p).clone()
}

fn of_two_references(p: &P) -> u8 {
    let some = Some(p);
    match some.as_ref() {
        Some(twice) => twice.clone().0,
        None => 0,
    }
}

fn of_mutable_reference(p: &mut Q) -> Q {
    p.clone()
}

fn behind_a_mutable_reference(p: &mut Holder<u8>) -> u8 {
    p.clone()
}

fn of_element(items: &Vec<P>) -> P {
    (&items[0]).clone()
}

fn of_local(q: Q) -> Q {
    let mut q = q;
    let copy = q.clone();
    println!("{}", q.0);
    copy
}

fn of_holder_with_a_clone(n: u8) -> u8 {
    let mut holder = Holder { item: Q(1), n };
    let copy = holder.clone();
    println!("{}", copy.item.0);
    holder.n += 1;
    copy.n
}

fn of_holder_without_a_clone(n: u8) -> u8 {
    let mut holder = Holder { item: Raw(1), n };
    let taken = holder.clone();
    println!("{}", holder.item.0);
    taken + holder.n / 2
}

fn into_of_value(p: P) -> Tag {
    let tag: Tag = p.into();
    tag
}

fn into_of_reference(p: &P) -> Tag {
    Eat::into(p)
}

fn into_of_local(q: Q) -> Tag {
    let mut q = q;
    q.0 += 1;
    let tag: Tag = q.into();
    tag
}

fn own_of_value(own: Own) -> Own {
    own.clone()
}

fn own_of_reference(own: &Own) -> Own {
    own.clone()
}

fn own_into_of_reference(own: &Own) -> Tag {
    own.into()
}

fn own_into_of_value(own: Own) -> Tag {
    let tag: Tag = own.into();
    tag
}

fn in_generic<T: Clone + Named>(item: &T) -> T {
    item.clone()
}

fn in_generic_by_value<T: Clone + Named>(item: T) -> u8 {
    item.clone()
}

fn in_generic_without_a_clone<T: Named>(item: T) -> u8 {
    item.clone()
}

pub trait Named {
    fn clone(self) -> u8;
}

impl Named for Own {
    fn clone(self) -> u8 {
        println!("  Own by its name");
        self.0
    }
}

impl Named for Raw {
    fn clone(self) -> u8 {
        self.0 + 1
    }
}

fn of_object(shape: Box<dyn Shape>) -> u8 {
    shape.clone()
}

fn equal_of_object(shape: &dyn Shape, n: u8) -> bool {
    shape.eq(n)
}

fn compared(q: &mut Q) -> u8 {
    q.cmp(3)
}

pub fn run() {
    println!("{}", of_value(P(1)).0);
    println!("{}", of_reference(&P(1)).0);
    println!("{}", of_dereference(&Q(1)).0);
    println!("{}", of_borrow(P(1)).0);
    println!("{}", of_two_references(&P(1)));
    println!("{}", of_mutable_reference(&mut Q(1)).0);
    println!("{}", behind_a_mutable_reference(&mut Holder { item: 1, n: 2 }));
    println!("{}", of_element(&vec![P(1)]).0);
    println!("{}", of_local(Q(1)).0);
    println!("{}", of_holder_with_a_clone(3));
    println!("{}", of_holder_without_a_clone(3));
    println!("{}", into_of_value(P(1)).0);
    println!("{}", into_of_reference(&P(1)).0);
    println!("{}", into_of_local(Q(1)).0);
    println!("{}", own_of_value(Own(1)).0);
    println!("{}", own_of_reference(&Own(1)).0);
    println!("{}", own_into_of_reference(&Own(1)).0);
    println!("{}", own_into_of_value(Own(1)).0);
    println!("{}", in_generic(&Own(1)).0);
    println!("{}", in_generic_without_a_clone(Own(1)));
    println!("{}", in_generic_without_a_clone(Raw(1)));
    println!("{}", of_object(Box::new(Raw(4))));
    println!("{}", equal_of_object(&Raw(4), 4));
    println!("{}", compared(&mut Q(1)));
}
