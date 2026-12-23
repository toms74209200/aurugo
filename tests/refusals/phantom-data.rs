use std::marker::PhantomData;

struct Id<T> {
    number: u32,
    of: PhantomData<T>,
}
