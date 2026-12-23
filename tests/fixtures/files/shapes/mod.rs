pub mod kinds;
mod side;

pub use side::Side;

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Square(Side),
    Pair(Vec<Shape>),
}
