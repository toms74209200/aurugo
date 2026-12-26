use crate::go;
use crate::primitive::{Equality, Operator};
use crate::texts::Alone;

pub(super) fn read_alone(method: Alone, value: go::Expr) -> go::Expr {
    match method {
        Alone::Itself => value,
        Alone::IsEmpty => go::Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(value),
            right: Box::new(go::Expr::Text(String::new())),
        },
    }
}
