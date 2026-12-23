use super::*;

pub mod squares;

pub fn area(shape: &Shape) -> u8 {
    match shape {
        Shape::Square(side) => squares::square(*side),
        Shape::Pair(shapes) => super::super::total(shapes),
    }
}
