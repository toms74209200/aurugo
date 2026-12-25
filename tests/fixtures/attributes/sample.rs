#![forbid(unsafe_code)]
#![warn(clippy::pedantic)]
#![doc = "Attributes that do not change what the program does"]

#[must_use]
#[inline(always)]
pub fn half(#[expect(unused_mut, reason = "shown")] mut value: u8) -> u8 {
    #![doc = "inside"]
    value / 2
}

#[deprecated(since = "1.0", note = "use `half` [instead}")]
#[cold]
pub fn old_half(value: u8) -> u8 {
    value / 2
}

#[must_use = "a place"]
#[derive(Debug, Clone)]
#[non_exhaustive]
#[derive(PartialEq)]
pub struct Place {
    #[doc = "from the left"]
    pub x: u8,
    #[doc(alias = "row")]
    pub y: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Way {
    #[doc = "none"]
    Still,
    #[deprecated]
    By(#[doc = "how far"] u8),
    #[non_exhaustive]
    To {
        #[doc = "where"]
        x: u8,
    },
}

#[diagnostic::on_unimplemented(message = "no steps")]
pub trait Steps {
    #![doc = "inside"]

    #[must_use]
    fn steps(#[warn(unused)] &self) -> u8;

    #[inline]
    fn twice(&self) -> u8 {
        self.steps() * 2
    }
}

#[warn(unused)]
impl Steps for Way {
    #![doc = "inside"]

    #[inline(never)]
    fn steps(&self) -> u8 {
        #[warn(unreachable_patterns)]
        match self {
            #[warn(unused)]
            Way::Still => 0,
            #[cfg(not(test))]
            Way::By(count) => *count,
            Way::To { #[warn(unused)] x } => *x,
        }
    }
}

#[warn(unused)]
#[doc = "names"]
pub mod kinds {
    #![warn(unused)]
    #[warn(unused_imports)]
    pub use super::Way;
}

pub fn count<#[warn(unused)] T>(values: &Vec<T>) -> usize {
    values.len()
}

pub fn moved(place: &Place, way: &Way) -> Place {
    #[warn(clippy::let_and_return)]
    let moved = Place {
        #[warn(unused)]
        x: place.x + way.steps(),
        ..place.clone()
    };
    #[warn(unused)]
    if moved.x > 200 {
        #[warn(clippy::needless_return)]
        return place.clone();
    }
    #[warn(unused)]
    moved
}

pub fn sums(values: &[u8]) -> Vec<u8> {
    #[warn(unused_imports)]
    use std::vec::Vec;
    let add = |#[warn(unused)] left: u8, #[warn(unused)] right: u8| left + right;
    #[warn(unused)]
    let mut sums: Vec<u8> = vec![#[warn(unused)] 0, 1];
    #[warn(unused)]
    for value in values {
        #[warn(unused)]
        sums.push(add(#[warn(unused)] *value, 1));
    }
    sums
}
