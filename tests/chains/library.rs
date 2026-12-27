use std::cell::RefCell;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::num::NonZero;
use std::ops::{ControlFlow, Try};
use std::rc::Rc;

use crate::world::{Value, paired};

pub trait Element {
    fn value(self) -> Value;
}

impl Element for Value {
    fn value(self) -> Value {
        self
    }
}

impl Element for (Value, Value) {
    fn value(self) -> Value {
        paired(self.0, self.1)
    }
}

impl Element for (usize, Value) {
    fn value(self) -> Value {
        paired(self.0 as Value, self.1)
    }
}

type Each<'a> = &'a mut dyn FnMut(Value);
type EachUntil<'a> = &'a mut dyn FnMut(Value) -> ControlFlow<()>;

trait Forwarding {
    fn next(&mut self) -> Option<Value>;
    fn nth(&mut self, n: usize) -> Option<Value>;
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>>;
    fn find(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value>;
    fn try_fold(&mut self, each: EachUntil<'_>) -> ControlFlow<()>;
    fn fold(self: Box<Self>, each: Each<'_>);
    fn count(self: Box<Self>) -> usize;
    fn last(self: Box<Self>) -> Option<Value>;
}

impl<T: Element + Copy, I: Iterator<Item = T>> Forwarding for I {
    fn next(&mut self) -> Option<Value> {
        Iterator::next(self).map(T::value)
    }

    fn nth(&mut self, n: usize) -> Option<Value> {
        Iterator::nth(self, n).map(T::value)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        Iterator::advance_by(self, n)
    }

    fn find(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value> {
        Iterator::find(self, |element| holds(element.value())).map(T::value)
    }

    fn try_fold(&mut self, each: EachUntil<'_>) -> ControlFlow<()> {
        Iterator::try_fold(self, (), |(), element| each(element.value()))
    }

    fn fold(self: Box<Self>, each: Each<'_>) {
        Iterator::fold(*self, (), |(), element| each(element.value()));
    }

    fn count(self: Box<Self>) -> usize {
        Iterator::count(*self)
    }

    fn last(self: Box<Self>) -> Option<Value> {
        Iterator::last(*self).map(T::value)
    }
}

struct Lent(Rc<RefCell<Values>>);

impl Forwarding for Lent {
    fn next(&mut self) -> Option<Value> {
        Iterator::next(&mut &mut *self.0.borrow_mut())
    }

    fn nth(&mut self, n: usize) -> Option<Value> {
        Iterator::nth(&mut &mut *self.0.borrow_mut(), n)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        Iterator::advance_by(&mut &mut *self.0.borrow_mut(), n)
    }

    fn find(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value> {
        Iterator::find(&mut &mut *self.0.borrow_mut(), |value| holds(*value))
    }

    fn try_fold(&mut self, each: EachUntil<'_>) -> ControlFlow<()> {
        Iterator::try_fold(&mut &mut *self.0.borrow_mut(), (), |(), value| each(value))
    }

    fn fold(self: Box<Self>, each: Each<'_>) {
        Iterator::fold(&mut *self.0.borrow_mut(), (), |(), value| each(value));
    }

    fn count(self: Box<Self>) -> usize {
        Iterator::count(&mut *self.0.borrow_mut())
    }

    fn last(self: Box<Self>) -> Option<Value> {
        Iterator::last(&mut *self.0.borrow_mut())
    }
}

#[derive(Debug, Clone, Copy)]
enum Fusing {
    ByType,
    Unknown,
}

pub struct Std {
    iterator: Box<dyn Forwarding>,
    fusing: Fusing,
}

pub struct Fused;
pub struct Unfused;

pub struct Typed<T, F> {
    iterator: Box<dyn Forwarding>,
    element: fn(Value) -> T,
    fusing: PhantomData<F>,
}

pub type Values = Typed<Value, Unfused>;

#[derive(Clone)]
pub struct Variable {
    pub values: Rc<RefCell<Values>>,
    fusing: Fusing,
}

impl From<Std> for Variable {
    fn from(iterator: Std) -> Self {
        let fusing = iterator.fusing;
        let values = Rc::new(RefCell::new(iterator.values()));
        Variable { values, fusing }
    }
}

impl Variable {
    pub fn by_ref(&self) -> Std {
        let iterator = Box::new(Lent(Rc::clone(&self.values)));
        let fusing = self.fusing;
        Std { iterator, fusing }
    }
}

impl Std {
    pub fn fused<T: Element + Copy>(iterator: impl Iterator<Item = T> + 'static) -> Self {
        let iterator = Box::new(iterator);
        let fusing = Fusing::ByType;
        Std { iterator, fusing }
    }

    pub fn unfused(iterator: impl Iterator<Item = Value> + 'static) -> Self {
        let iterator = Box::new(iterator);
        let fusing = Fusing::Unknown;
        Std { iterator, fusing }
    }

    pub fn values(self) -> Values {
        self.typed(|value| value)
    }

    fn typed<T, F>(self, element: fn(Value) -> T) -> Typed<T, F> {
        Typed {
            iterator: self.iterator,
            element,
            fusing: PhantomData,
        }
    }

    pub fn adapted<T: Element + Copy, I: Iterator<Item = T> + 'static>(
        self,
        adapter: impl FnOnce(Values) -> I,
    ) -> Self {
        let fusing = self.fusing;
        let iterator = Box::new(adapter(self.values()));
        Std { iterator, fusing }
    }

    pub fn joined<T: Element + Copy, I: Iterator<Item = T> + 'static>(
        self,
        second: Self,
        adapter: impl FnOnce(Values, Values) -> I,
    ) -> Self {
        let fusing = match (self.fusing, second.fusing) {
            (Fusing::ByType, Fusing::ByType) => Fusing::ByType,
            (Fusing::Unknown, _) | (_, Fusing::Unknown) => Fusing::Unknown,
        };
        let iterator = Box::new(adapter(self.values(), second.values()));
        Std { iterator, fusing }
    }

    pub fn flat_mapped<I: IntoIterator<Item = Value> + 'static>(
        self,
        change: impl FnMut(Value) -> I + 'static,
    ) -> Self {
        match self.fusing {
            Fusing::ByType => Std::fused(self.typed::<_, Fused>(|value| value).flat_map(change)),
            Fusing::Unknown => Std::fused(self.typed::<_, Unfused>(|value| value).flat_map(change)),
        }
    }

    pub fn flattened<I: IntoIterator<Item = Value> + 'static>(self, parts: fn(Value) -> I) -> Self {
        match self.fusing {
            Fusing::ByType => Std::fused(self.typed::<_, Fused>(parts).flatten()),
            Fusing::Unknown => Std::fused(self.typed::<_, Unfused>(parts).flatten()),
        }
    }
}

impl<T, F> Iterator for Typed<T, F> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.iterator.next().map(self.element)
    }

    fn nth(&mut self, n: usize) -> Option<T> {
        self.iterator.nth(n).map(self.element)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.iterator.advance_by(n)
    }

    fn find<P: FnMut(&T) -> bool>(&mut self, mut holds: P) -> Option<T> {
        let element = self.element;
        let found = self.iterator.find(&mut |value| holds(&element(value)));
        found.map(element)
    }

    fn try_fold<B, F2: FnMut(B, T) -> R, R: Try<Output = B>>(&mut self, init: B, mut f: F2) -> R {
        let mut so_far = Some(init);
        let mut left = None;
        let element = self.element;
        let _ = self.iterator.try_fold(&mut |value| {
            let init = so_far.take().expect("a fold that goes on has a result");
            match f(init, element(value)).branch() {
                ControlFlow::Continue(result) => {
                    so_far = Some(result);
                    ControlFlow::Continue(())
                }
                ControlFlow::Break(residual) => {
                    left = Some(R::from_residual(residual));
                    ControlFlow::Break(())
                }
            }
        });
        let result = left.or_else(|| so_far.map(R::from_output));
        result.expect("a fold ends with a result")
    }

    fn fold<B, F2: FnMut(B, T) -> B>(self, init: B, mut f: F2) -> B {
        let mut result = Some(init);
        let element = self.element;
        self.iterator.fold(&mut |value| {
            result = result.take().map(|so_far| f(so_far, element(value)));
        });
        result.expect("each step gives a result")
    }

    fn count(self) -> usize {
        self.iterator.count()
    }

    fn last(self) -> Option<T> {
        self.iterator.last().map(self.element)
    }
}

impl<T> FusedIterator for Typed<T, Fused> {}
