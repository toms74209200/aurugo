pub mod inline {
    pub mod deep;

    pub fn fourth(a: u8) -> u8 {
        deep::half(deep::half(a))
    }
}
mod parity;
pub mod shapes;
pub mod r#type;

pub use parity::is_even;
use shapes::{Shape, kinds};

pub fn total(shapes: &[Shape]) -> u8 {
    let mut total = 0;
    for shape in shapes {
        total += kinds::area(shape);
    }
    total
}

pub fn is_seven(a: u8) -> bool {
    parity::is_odd(a) && inline::fourth(a) == 1 && r#type::same(a) == 7
}
