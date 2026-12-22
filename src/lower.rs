use crate::go;
use crate::names::{self, PackageName};
use crate::program::{Block, Depth, Expr, Function, Program, Tail};

pub(crate) fn lower(package: &PackageName, program: &Program) -> go::File {
    let functions = program.functions.iter().map(function).collect();
    go::File {
        package: package.clone(),
        functions,
    }
}

fn function(source: &Function) -> go::Function {
    let locals = source.params.iter().fold(Vec::new(), |taken, param| {
        let name = names::local(&param.name, &taken);
        [taken, vec![name]].concat()
    });
    let types = source.params.iter().map(|param| param.ty);
    go::Function {
        name: names::exported(&source.name),
        parameters: locals.iter().cloned().zip(types).collect(),
        result: source.result,
        body: block(&source.body, locals),
    }
}

fn block(source: &Block, outer: Vec<String>) -> Vec<go::Statement> {
    let (lets, locals) = source.lets.iter().enumerate().fold(
        (Vec::new(), outer),
        |(statements, locals), (index, binding)| {
            let name = names::local(&binding.local.name, &locals);
            let depth = Depth(locals.len());
            let used = source.lets[index + 1..]
                .iter()
                .any(|later| mentions(&later.init, depth))
                || tail_mentions(&source.tail, depth);
            let var = go::Statement::Var {
                name: name.clone(),
                ty: binding.local.ty,
                init: expr(&binding.init, &locals),
            };
            let discard = (!used).then(|| go::Statement::Discard(name.clone()));
            let statements = statements
                .into_iter()
                .chain([var])
                .chain(discard)
                .collect::<Vec<_>>();
            (statements, [locals, vec![name]].concat())
        },
    );
    let tail = match &source.tail {
        Tail::Value(value) => go::Statement::Return(expr(value, &locals)),
        Tail::If {
            condition,
            then,
            otherwise,
        } => go::Statement::If {
            condition: expr(condition, &locals),
            then: block(then, locals.clone()),
            otherwise: block(otherwise, locals),
        },
    };
    lets.into_iter().chain([tail]).collect()
}

fn expr(source: &Expr, locals: &[String]) -> go::Expr {
    match source {
        Expr::Bool(value) => go::Expr::Bool(*value),
        Expr::Integer { sign, magnitude } => go::Expr::Integer {
            sign: *sign,
            magnitude: *magnitude,
        },
        Expr::Local(Depth(depth)) => go::Expr::Local(locals[*depth].clone()),
        Expr::Not(operand) => go::Expr::Not(Box::new(expr(operand, locals))),
        Expr::Binary {
            operator,
            left,
            right,
        } => go::Expr::Binary {
            operator: *operator,
            left: Box::new(expr(left, locals)),
            right: Box::new(expr(right, locals)),
        },
        Expr::Call { function, args } => go::Expr::Call {
            function: names::exported(function),
            arguments: args.iter().map(|arg| expr(arg, locals)).collect(),
        },
    }
}

fn mentions(source: &Expr, local: Depth) -> bool {
    match source {
        Expr::Bool(_) | Expr::Integer { .. } => false,
        Expr::Local(depth) => *depth == local,
        Expr::Not(operand) => mentions(operand, local),
        Expr::Binary { left, right, .. } => mentions(left, local) || mentions(right, local),
        Expr::Call { args, .. } => args.iter().any(|arg| mentions(arg, local)),
    }
}

fn tail_mentions(tail: &Tail, local: Depth) -> bool {
    match tail {
        Tail::Value(value) => mentions(value, local),
        Tail::If {
            condition,
            then,
            otherwise,
        } => {
            mentions(condition, local)
                || [then, otherwise].into_iter().any(|branch| {
                    branch
                        .lets
                        .iter()
                        .any(|binding| mentions(&binding.init, local))
                        || tail_mentions(&branch.tail, local)
                })
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{PackageName, transpile};
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_lower_with_bodies_then_returns_go_bodies() {
        let cases = [
            ("true", "\treturn true\n"),
            ("a == 0x10", "\treturn a == 16\n"),
            ("-128 == -1i8", "\treturn -128 == -1\n"),
            ("!(a == b)", "\treturn !(a == b)\n"),
            ("let a = a < b; a", "\tvar a2 bool = a < b\n\treturn a2\n"),
            ("let c = a == b; !c", "\tvar c bool = a == b\n\treturn !c\n"),
            (
                "let c: u8 = 1; true",
                "\tvar c uint8 = 1\n\t_ = c\n\treturn true\n",
            ),
            (
                "let c: u8 = 1; let d = c; f(d, 2) || !f(1, 2)",
                "\tvar c uint8 = 1\n\tvar d uint8 = c\n\treturn F(d, 2) || !F(1, 2)\n",
            ),
            (
                "let c = a; if a < b { let d = c; d == 1 } else { true }",
                "\tvar c uint8 = a\n\tif a < b {\n\t\tvar d uint8 = c\n\t\treturn d == 1\n\t} else {\n\t\treturn true\n\t}\n",
            ),
            (
                "let c = a; if a < b { true } else if c == 1 { true } else { false }",
                "\tvar c uint8 = a\n\tif a < b {\n\t\treturn true\n\t} else {\n\t\tif c == 1 {\n\t\t\treturn true\n\t\t} else {\n\t\t\treturn false\n\t\t}\n\t}\n",
            ),
        ];
        let package_name = format!("p{}", RandomState::new().hash_one("package"));
        let package = package_name.parse::<PackageName>().unwrap();

        for (body, expected) in cases {
            let source = format!("fn f(a: u8, b: u8) -> bool {{ {body} }}");
            let go = format!(
                "package {package_name}\n\nfunc F(a uint8, b uint8) bool {{\n{expected}}}\n"
            );
            assert_eq!(transpile(&package, &source), Ok(go), "{body}");
        }
    }
}
