use crate::at_least_one::AtLeastOne;
use crate::syntax::{Fields, Listed, Pattern, PatternForm};

pub(super) fn leaves(alternatives: &AtLeastOne<Pattern>) -> AtLeastOne<Pattern> {
    let first = leaves_of(&alternatives.first);
    let more = alternatives.more.iter().map(leaves_of);
    more.fold(first, AtLeastOne::followed_by)
}

fn leaves_of(pattern: &Pattern) -> AtLeastOne<Pattern> {
    let line = pattern.line;
    let forms = match &pattern.form {
        PatternForm::Wildcard
        | PatternForm::Binding(_)
        | PatternForm::Bool(_)
        | PatternForm::Literal(_)
        | PatternForm::Range(_)
        | PatternForm::Text(_)
        | PatternForm::Path {
            fields: Fields::Unit,
            ..
        } => AtLeastOne::only(pattern.form.clone()),
        PatternForm::Grouped(alternatives) => return leaves(alternatives),
        PatternForm::Captured {
            capture,
            name,
            inside,
        } => leaves_of(inside).map(|inside| PatternForm::Captured {
            capture: *capture,
            name: name.clone(),
            inside: Box::new(inside),
        }),
        PatternForm::Reference(inside) => {
            leaves_of(inside).map(|inside| PatternForm::Reference(Box::new(inside)))
        }
        PatternForm::MutableReference(inside) => {
            leaves_of(inside).map(|inside| PatternForm::MutableReference(Box::new(inside)))
        }
        PatternForm::Tuple(written) => {
            in_every_field(written, |inside| leaves(inside).map(AtLeastOne::only))
                .map(PatternForm::Tuple)
        }
        PatternForm::Path {
            path,
            fields: Fields::Tuple(written),
        } => {
            in_every_field(written, |inside| leaves(inside).map(AtLeastOne::only)).map(|written| {
                let path = path.clone();
                let fields = Fields::Tuple(written);
                PatternForm::Path { path, fields }
            })
        }
        PatternForm::Path {
            path,
            fields: Fields::Named(written),
        } => {
            let written = in_every_field(written, |(name, inside)| {
                leaves(inside).map(|leaf| (name.clone(), AtLeastOne::only(leaf)))
            });
            written.map(|written| {
                let path = path.clone();
                let fields = Fields::Named(written);
                PatternForm::Path { path, fields }
            })
        }
    };
    forms.map(|form| Pattern { line, form })
}

fn in_every_field<F: Clone>(
    written: &[Listed<F>],
    leaves: impl Fn(&F) -> AtLeastOne<F>,
) -> AtLeastOne<Vec<Listed<F>>> {
    written
        .iter()
        .fold(AtLeastOne::only(Vec::new()), |before, listed| {
            let next = match listed {
                Listed::Field(field) => leaves(field).map(Listed::Field),
                Listed::Rest => AtLeastOne::only(Listed::Rest),
            };
            let followed = before.map(|before| {
                let next = next.borrowed();
                next.map(|next| before.iter().chain([next]).cloned().collect())
            });
            let more = followed.more.into_iter();
            more.fold(followed.first, AtLeastOne::followed_by)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    #[test]
    fn when_leaves_with_alternatives_then_returns_each_choice_as_written() {
        let cases = [
            ("a", "a"),
            (
                "1 | _ | true | 'a' | \"a\" | 1..",
                "1 | _ | true | 'a' | \"a\" | 1..",
            ),
            ("(1 | 2) | 3", "1 | 2 | 3"),
            ("((1 | 2) | (3 | 4))", "1 | 2 | 3 | 4"),
            ("(1 | 2, 3 | 4)", "(1, 3) | (1, 4) | (2, 3) | (2, 4)"),
            (
                "(1 | 2, a, 3 | 4, 5 | 6)",
                "(1, a, 3, 5) | (1, a, 3, 6) | (1, a, 4, 5) | (1, a, 4, 6)
                | (2, a, 3, 5) | (2, a, 3, 6) | (2, a, 4, 5) | (2, a, 4, 6)",
            ),
            (
                "(1 | 2, .., 3 | 4)",
                "(1, .., 3) | (1, .., 4) | (2, .., 3) | (2, .., 4)",
            ),
            ("()", "()"),
            ("E::A | E::B(1 | 2, ..)", "E::A | E::B(1, ..) | E::B(2, ..)"),
            (
                "S { b: 1 | 2, a: 3 | 4, .. }",
                "S { b: 1, a: 3, .. } | S { b: 1, a: 4, .. } | S { b: 2, a: 3, .. } | S { b: 2, a: 4, .. }",
            ),
            (
                "S { a, b: Some((a, _) | (_, a)) }",
                "S { a, b: Some((a, _)) } | S { a, b: Some((_, a)) }",
            ),
            ("a @ (1 | 2..)", "a @ 1 | a @ 2.."),
            (
                "ref mut a @ (1 | b @ (2 | _))",
                "ref mut a @ 1 | ref mut a @ b @ 2 | ref mut a @ b @ _",
            ),
            ("&(1 | 2)", "&1 | &2"),
            ("&mut (1 | 2)", "&mut 1 | &mut 2"),
        ];
        for (written, expected) in cases {
            let [found, expected] = [written, expected].map(|pattern| {
                let pattern = pattern.replace('\n', " ");
                let file = parse(0, &format!("fn f(({pattern}): u8) {{}}")).unwrap();
                let mut functions = file.items.functions.into_iter();
                let parameters = functions.next().unwrap().item.signature.parameters;
                parameters.into_iter().next().unwrap().pattern
            });
            let form = PatternForm::Grouped(Box::new(leaves(&AtLeastOne::only(found))));
            assert_eq!(form, expected.form, "{written}");
        }
    }
}
