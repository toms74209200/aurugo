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

impl<T: Element, U: Element> Element for (T, U) {
    fn value(self) -> Value {
        paired(self.0.value(), self.1.value())
    }
}

impl Element for usize {
    fn value(self) -> Value {
        self as Value
    }
}

type Each<'a> = &'a mut dyn FnMut(Value);
type EachUntil<'a> = &'a mut dyn FnMut(Value) -> ControlFlow<()>;

trait Forwarding {
    fn size_hint(&self) -> (usize, Option<usize>);
    fn next(&mut self) -> Option<Value>;
    fn nth(&mut self, n: usize) -> Option<Value>;
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>>;
    fn find(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value>;
    fn try_fold(&mut self, each: EachUntil<'_>) -> ControlFlow<()>;
    fn fold(self: Box<Self>, each: Each<'_>);
    fn count(self: Box<Self>) -> usize;
    fn last(self: Box<Self>) -> Option<Value>;
}

trait FromEnd: Forwarding {
    fn next_back(&mut self) -> Option<Value>;
    fn nth_back(&mut self, n: usize) -> Option<Value>;
    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>>;
    fn rfind(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value>;
    fn try_rfold(&mut self, each: EachUntil<'_>) -> ControlFlow<()>;
    fn rfold(self: Box<Self>, each: Each<'_>);
}

impl<T: Element + Copy, I: Iterator<Item = T>> Forwarding for I {
    fn size_hint(&self) -> (usize, Option<usize>) {
        Iterator::size_hint(self)
    }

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

impl<T: Element + Copy, I: DoubleEndedIterator<Item = T>> FromEnd for I {
    fn next_back(&mut self) -> Option<Value> {
        DoubleEndedIterator::next_back(self).map(T::value)
    }

    fn nth_back(&mut self, n: usize) -> Option<Value> {
        DoubleEndedIterator::nth_back(self, n).map(T::value)
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        DoubleEndedIterator::advance_back_by(self, n)
    }

    fn rfind(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value> {
        DoubleEndedIterator::rfind(self, |element| holds(element.value())).map(T::value)
    }

    fn try_rfold(&mut self, each: EachUntil<'_>) -> ControlFlow<()> {
        DoubleEndedIterator::try_rfold(self, (), |(), element| each(element.value()))
    }

    fn rfold(self: Box<Self>, each: Each<'_>) {
        DoubleEndedIterator::rfold(*self, (), |(), element| each(element.value()));
    }
}

struct Lent(Rc<RefCell<Values>>);

impl Forwarding for Lent {
    fn size_hint(&self) -> (usize, Option<usize>) {
        Iterator::size_hint(&*self.0.borrow())
    }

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

impl FromEnd for Lent {
    fn next_back(&mut self) -> Option<Value> {
        DoubleEndedIterator::next_back(&mut &mut *self.0.borrow_mut())
    }

    fn nth_back(&mut self, n: usize) -> Option<Value> {
        DoubleEndedIterator::nth_back(&mut &mut *self.0.borrow_mut(), n)
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        DoubleEndedIterator::advance_back_by(&mut &mut *self.0.borrow_mut(), n)
    }

    fn rfind(&mut self, holds: &mut dyn FnMut(Value) -> bool) -> Option<Value> {
        DoubleEndedIterator::rfind(&mut &mut *self.0.borrow_mut(), |value| holds(*value))
    }

    fn try_rfold(&mut self, each: EachUntil<'_>) -> ControlFlow<()> {
        DoubleEndedIterator::try_rfold(&mut &mut *self.0.borrow_mut(), (), |(), value| each(value))
    }

    fn rfold(self: Box<Self>, each: Each<'_>) {
        DoubleEndedIterator::rfold(&mut *self.0.borrow_mut(), (), |(), value| each(value));
    }
}

enum Dynamic {
    Forwards(Box<dyn Forwarding>),
    FromBothEnds(Box<dyn FromEnd>),
}

impl Dynamic {
    fn forwards(&mut self) -> &mut dyn Forwarding {
        match self {
            Dynamic::Forwards(iterator) => &mut **iterator,
            Dynamic::FromBothEnds(iterator) => &mut **iterator,
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Dynamic::Forwards(iterator) => iterator.size_hint(),
            Dynamic::FromBothEnds(iterator) => iterator.size_hint(),
        }
    }

    fn whole(self) -> Box<dyn Forwarding> {
        match self {
            Dynamic::Forwards(iterator) => iterator,
            Dynamic::FromBothEnds(iterator) => iterator,
        }
    }

    fn both_ends(&mut self) -> &mut dyn FromEnd {
        match self {
            Dynamic::Forwards(_) => panic!("{NO_END}"),
            Dynamic::FromBothEnds(iterator) => &mut **iterator,
        }
    }

    fn whole_with_both_ends(self) -> Box<dyn FromEnd> {
        match self {
            Dynamic::Forwards(_) => panic!("{NO_END}"),
            Dynamic::FromBothEnds(iterator) => iterator,
        }
    }
}

const NO_END: &str = "Rust has no `rev` for this iterator";

#[derive(Debug, Clone, Copy)]
enum Fusing {
    ByType,
    Unknown,
}

pub struct Std {
    iterator: Dynamic,
    fusing: Fusing,
}

pub struct Fused;
pub struct Unfused;

pub struct Typed<T, F> {
    iterator: Dynamic,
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
        let iterator = Dynamic::FromBothEnds(Box::new(Lent(Rc::clone(&self.values))));
        let fusing = self.fusing;
        Std { iterator, fusing }
    }
}

impl Std {
    pub fn fused<T: Element + Copy>(
        iterator: impl DoubleEndedIterator<Item = T> + 'static,
    ) -> Self {
        let iterator = Dynamic::FromBothEnds(Box::new(iterator));
        let fusing = Fusing::ByType;
        Std { iterator, fusing }
    }

    pub fn fused_forwards<T: Element + Copy>(iterator: impl Iterator<Item = T> + 'static) -> Self {
        let iterator = Dynamic::Forwards(Box::new(iterator));
        let fusing = Fusing::ByType;
        Std { iterator, fusing }
    }

    pub fn unfused_from_both_ends(
        iterator: impl DoubleEndedIterator<Item = Value> + 'static,
    ) -> Self {
        let iterator = Dynamic::FromBothEnds(Box::new(iterator));
        let fusing = Fusing::Unknown;
        Std { iterator, fusing }
    }

    pub fn unfused(iterator: impl Iterator<Item = Value> + 'static) -> Self {
        let iterator = Dynamic::Forwards(Box::new(iterator));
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

    pub fn adapted<T: Element + Copy, I: DoubleEndedIterator<Item = T> + 'static>(
        self,
        adapter: impl FnOnce(Values) -> I,
    ) -> Self {
        let fusing = self.fusing;
        let iterator = Dynamic::FromBothEnds(Box::new(adapter(self.values())));
        Std { iterator, fusing }
    }

    pub fn adapted_forwards<T: Element + Copy, I: Iterator<Item = T> + 'static>(
        self,
        adapter: impl FnOnce(Values) -> I,
    ) -> Self {
        let fusing = self.fusing;
        let iterator = Dynamic::Forwards(Box::new(adapter(self.values())));
        Std { iterator, fusing }
    }

    pub fn chained(self, second: Self) -> Self {
        self.joined(second, |first, second| {
            Dynamic::FromBothEnds(Box::new(first.chain(second)))
        })
    }

    pub fn zipped(self, right: Self) -> Self {
        self.joined(right, |left, right| {
            Dynamic::FromBothEnds(Box::new(left.zip(right)))
        })
    }

    fn joined(self, second: Self, adapter: impl FnOnce(Values, Values) -> Dynamic) -> Self {
        let fusing = match (self.fusing, second.fusing) {
            (Fusing::ByType, Fusing::ByType) => Fusing::ByType,
            (Fusing::Unknown, _) | (_, Fusing::Unknown) => Fusing::Unknown,
        };
        let iterator = adapter(self.values(), second.values());
        Std { iterator, fusing }
    }

    pub fn flat_mapped<I: IntoIterator<Item = Value, IntoIter: DoubleEndedIterator> + 'static>(
        self,
        change: impl FnMut(Value) -> I + 'static,
    ) -> Self {
        match self.fusing {
            Fusing::ByType => Std::fused(self.typed::<_, Fused>(|value| value).flat_map(change)),
            Fusing::Unknown => Std::unfused_from_both_ends(
                self.typed::<_, Unfused>(|value| value).flat_map(change),
            ),
        }
    }

    pub fn flattened<I: IntoIterator<Item = Value, IntoIter: DoubleEndedIterator> + 'static>(
        self,
        parts: fn(Value) -> I,
    ) -> Self {
        match self.fusing {
            Fusing::ByType => Std::fused(self.typed::<_, Fused>(parts).flatten()),
            Fusing::Unknown => {
                Std::unfused_from_both_ends(self.typed::<_, Unfused>(parts).flatten())
            }
        }
    }
}

impl<T, F> Iterator for Typed<T, F> {
    type Item = T;

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iterator.size_hint()
    }

    fn next(&mut self) -> Option<T> {
        self.iterator.forwards().next().map(self.element)
    }

    fn nth(&mut self, n: usize) -> Option<T> {
        self.iterator.forwards().nth(n).map(self.element)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.iterator.forwards().advance_by(n)
    }

    fn find<P: FnMut(&T) -> bool>(&mut self, mut holds: P) -> Option<T> {
        let element = self.element;
        let found = self
            .iterator
            .forwards()
            .find(&mut |value| holds(&element(value)));
        found.map(element)
    }

    fn try_fold<B, F2: FnMut(B, T) -> R, R: Try<Output = B>>(&mut self, init: B, f: F2) -> R {
        let element = self.element;
        until_left(init, f, element, |each| {
            self.iterator.forwards().try_fold(each)
        })
    }

    fn fold<B, F2: FnMut(B, T) -> B>(self, init: B, f: F2) -> B {
        to_the_end(init, f, self.element, |each| {
            self.iterator.whole().fold(each)
        })
    }

    fn count(self) -> usize {
        self.iterator.whole().count()
    }

    fn last(self) -> Option<T> {
        self.iterator.whole().last().map(self.element)
    }
}

impl<T, F> DoubleEndedIterator for Typed<T, F> {
    fn next_back(&mut self) -> Option<T> {
        self.iterator.both_ends().next_back().map(self.element)
    }

    fn nth_back(&mut self, n: usize) -> Option<T> {
        self.iterator.both_ends().nth_back(n).map(self.element)
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        self.iterator.both_ends().advance_back_by(n)
    }

    fn rfind<P: FnMut(&T) -> bool>(&mut self, mut holds: P) -> Option<T> {
        let element = self.element;
        let mut holds = |value| holds(&element(value));
        self.iterator.both_ends().rfind(&mut holds).map(element)
    }

    fn try_rfold<B, F2: FnMut(B, T) -> R, R: Try<Output = B>>(&mut self, init: B, f: F2) -> R {
        let element = self.element;
        until_left(init, f, element, |each| {
            self.iterator.both_ends().try_rfold(each)
        })
    }

    fn rfold<B, F2: FnMut(B, T) -> B>(self, init: B, f: F2) -> B {
        to_the_end(init, f, self.element, |each| {
            self.iterator.whole_with_both_ends().rfold(each);
        })
    }
}

fn until_left<T, B, R: Try<Output = B>>(
    init: B,
    mut f: impl FnMut(B, T) -> R,
    element: fn(Value) -> T,
    fold: impl FnOnce(EachUntil<'_>) -> ControlFlow<()>,
) -> R {
    let mut so_far = Some(init);
    let mut left = None;
    let _ = fold(&mut |value| {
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

fn to_the_end<T, B>(
    init: B,
    mut f: impl FnMut(B, T) -> B,
    element: fn(Value) -> T,
    fold: impl FnOnce(Each<'_>),
) -> B {
    let mut result = Some(init);
    fold(&mut |value| {
        result = result.take().map(|so_far| f(so_far, element(value)));
    });
    result.expect("each step gives a result")
}

impl<T, F> ExactSizeIterator for Typed<T, F> {}

impl<T> FusedIterator for Typed<T, Fused> {}
