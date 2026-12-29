use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::go;
use crate::lower::matching::{Reading, joined, part};
use crate::lower::messages::without_references;
use crate::lower::{Lifted, Lowering};
use crate::names::ExportedName;
use crate::primitive::{Equality, Logical, Operator, Ordering};
use crate::program::{Expr, Inward, Kind, Storage, StoredField, Type};

pub(super) fn is_read_in_place(source: &Expr<Type>) -> bool {
    match &source.kind {
        Kind::Local(_)
        | Kind::Integer { .. }
        | Kind::Character(_)
        | Kind::Byte(_)
        | Kind::Constant(_)
        | Kind::Text(_) => true,
        Kind::Field {
            receiver: inside, ..
        }
        | Kind::Borrow(inside)
        | Kind::Dereference(inside) => is_read_in_place(inside),
        Kind::Tuple(parts) => parts.iter().all(is_read_in_place),
        _ => false,
    }
}

fn compared_parts(ty: &Type, sides: [go::Expr; 2]) -> AtLeastOne<[go::Expr; 2]> {
    let Type::Tuple(parts) = without_references(ty) else {
        return AtLeastOne {
            first: sides,
            more: Vec::new(),
        };
    };
    let compared = |(position, ty): (usize, &Rc<Type>)| {
        let field = [Inward::Field(StoredField {
            name: ExportedName::unnamed(position),
            storage: Storage::Direct,
        })];
        compared_parts(ty, sides.each_ref().map(|side| part(side, &field)))
    };
    let more = (1..).zip(&parts.more).map(compared);
    more.fold(compared((0, &parts.first)), AtLeastOne::followed_by)
}

fn first_difference(ordering: Ordering, parts: AtLeastOne<[go::Expr; 2]>) -> go::Expr {
    let AtLeastOne { first, more } = parts;
    let compared = |operator| {
        let [left, right] = first.clone().map(Box::new);
        go::Expr::Binary {
            operator,
            left,
            right,
        }
    };
    let Some(rest) = AtLeastOne::new(more) else {
        return compared(Operator::Ordering(ordering));
    };
    let strict = match ordering {
        Ordering::Less | Ordering::LessEqual => Ordering::Less,
        Ordering::Greater | Ordering::GreaterEqual => Ordering::Greater,
    };
    let is_equal = AtLeastOne {
        first: compared(Operator::Equality(Equality::Equal)),
        more: vec![first_difference(ordering, rest)],
    };
    let either = AtLeastOne {
        first: compared(Operator::Ordering(strict)),
        more: vec![joined(Logical::And, is_equal)],
    };
    joined(Logical::Or, either)
}

impl Lowering<'_, '_> {
    pub(super) fn ordering_of_tuples(
        &mut self,
        ordering: Ordering,
        sides: [(&Expr<Type>, go::Expr); 2],
    ) -> Lifted {
        let [(Expr { ty, .. }, _), _] = &sides;
        let [left, right] = sides.map(|(source, value)| {
            let before = Vec::new();
            let lifted = Lifted { before, value };
            match is_read_in_place(source) {
                true => lifted,
                false => self.apart(&source.ty, lifted, Reading::InPlace),
            }
        });
        let parts = compared_parts(ty, [left.value, right.value]);
        Lifted {
            before: left.before.into_iter().chain(right.before).collect(),
            value: first_difference(ordering, parts),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_ordering_of_tuples_with_places_then_returns_the_first_difference_that_decides() {
        let cases = [
            ("(u8,)", "a < b", "a.Field0 < b.Field0"),
            (
                "(u8, u8)",
                "a < b",
                "a.Field0 < b.Field0 || a.Field0 == b.Field0 && a.Field1 < b.Field1",
            ),
            (
                "(u8, u8)",
                "a <= b",
                "a.Field0 < b.Field0 || a.Field0 == b.Field0 && a.Field1 <= b.Field1",
            ),
            (
                "&(u8, u8)",
                "a > b",
                "a.Field0 > b.Field0 || a.Field0 == b.Field0 && a.Field1 > b.Field1",
            ),
            (
                "(u8, u8)",
                "a >= b",
                "a.Field0 > b.Field0 || a.Field0 == b.Field0 && a.Field1 >= b.Field1",
            ),
            (
                "(u8, u8)",
                "&a < &b",
                "a.Field0 < b.Field0 || a.Field0 == b.Field0 && a.Field1 < b.Field1",
            ),
            (
                "&((u8, u8),)",
                "(*a).0 < (*b).0",
                "a.Field0.Field0 < b.Field0.Field0 || a.Field0.Field0 == b.Field0.Field0 && a.Field0.Field1 < b.Field0.Field1",
            ),
            (
                "((u8, char), &str)",
                "a.0 < b.0",
                "a.Field0.Field0 < b.Field0.Field0 || a.Field0.Field0 == b.Field0.Field0 && a.Field0.Field1 < b.Field0.Field1",
            ),
            (
                "((u8, char), &str)",
                "a < ((1, 'c'), \"d\")",
                "a.Field0.Field0 < 1 || a.Field0.Field0 == 1 && (a.Field0.Field1 < 'c' || a.Field0.Field1 == 'c' && a.Field1 < \"d\")",
            ),
        ];
        for (ty, compared, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source = format!("fn f(a: {ty}, b: {ty}) -> bool {{ {compared} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("bool {{\n\treturn {expected}\n}}\n");
            assert!(file.contains(&expected), "{compared} gives {file}");
        }
    }

    #[test]
    fn when_ordering_of_tuples_with_calls_then_returns_each_part_stored_in_order() {
        let source = "fn g(a: u8) -> u8 { a } fn f(a: u8) -> bool { (g(1), a) < (g(2), g(3)) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "
\tvar value uint8 = G(1)
\tvar value2 uint8 = G(2)
\tvar value3 uint8 = G(3)
\treturn value < value2 || value == value2 && a < value3
";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_ordering_of_tuples_with_part_or_reference_of_a_call_then_returns_it_called_once() {
        let cases = [
            (
                "&g() < &(b, b)",
                "Tuple2[Tuple1[uint8], Tuple1[uint8]] = G()",
            ),
            ("g().0 < b", "Tuple1[uint8] = G().Field0"),
        ];
        for (compared, stored) in cases {
            let source = format!(
                "fn g() -> ((u8,), (u8,)) {{ ((1,), (2,)) }} fn f(b: (u8,)) -> bool {{ {compared} }}"
            );
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\tvar value {stored}\n\treturn value.");
            assert!(file.contains(&expected), "{file}");
        }
    }

    #[test]
    fn when_ordering_of_tuples_with_question_mark_then_returns_early_before_a_part_is_stored() {
        let source = "fn f(a: Option<u8>, b: u8) -> Option<bool> { Some((b, 1) < (a?, 2)) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected =
            "\tif !a.some {\n\t\treturn None[bool]()\n\t}\n\tvar value uint8 = a.value\n";
        assert!(file.contains(expected), "{file}");
    }

    #[test]
    fn when_ordering_with_nothing_to_store_after_a_condition_then_returns_it_in_the_expression() {
        let cases = [
            (
                "a < (1, 2)",
                "(a.Field0 < 1 || a.Field0 == 1 && a.Field1 < 2)",
            ),
            ("c[0] < 1", "c[0] < 1"),
        ];
        for (compared, expected) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let source =
                format!("fn f(a: (u8, u8), b: bool, c: &[u8]) -> bool {{ b && {compared} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let expected = format!("\treturn b && {expected}\n");
            assert!(file.contains(&expected), "{compared} gives {file}");
        }
    }

    #[test]
    fn when_ordering_of_tuples_with_element_after_a_condition_then_returns_it_read_inside_of_it() {
        let source = "fn f(a: &[(u8, u8)], i: usize) -> bool { i < a.len() && a[i] < (1, 2) }";
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let package = PackageName::Library(package.parse().unwrap());
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
        let expected = "\tif i < uint(len(a)) {\n\t\tvar value Tuple2[uint8, uint8] = a[i]\n";
        assert!(file.contains(expected), "{file}");
    }
}
