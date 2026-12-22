use std::fmt::{Display, Formatter, Result};

use crate::names::PackageName;
use crate::primitive::{Equality, Integer, Logical, Operator, Ordering, Type};

pub(crate) struct File {
    pub(crate) package: PackageName,
    pub(crate) functions: Vec<Function>,
}

pub(crate) struct Function {
    pub(crate) name: String,
    pub(crate) params: Vec<(String, Type)>,
    pub(crate) result: Type,
    pub(crate) body: Vec<Statement>,
}

pub(crate) enum Statement {
    Var {
        name: String,
        ty: Type,
        init: Expr,
    },
    Discard(String),
    Return(Expr),
    If {
        condition: Expr,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
}

pub(crate) enum Expr {
    Literal(String),
    Name(String),
    Not(Box<Expr>),
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        function: String,
        args: Vec<Expr>,
    },
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let functions: String = self
            .functions
            .iter()
            .map(|function| format!("\n{function}"))
            .collect();
        write!(f, "package {}\n{functions}", self.package)
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let Function { name, result, .. } = self;
        let params: Vec<String> = self
            .params
            .iter()
            .map(|(name, ty)| format!("{name} {ty}"))
            .collect();
        let params = params.join(", ");
        let body = statements(&self.body, 1);
        write!(f, "func {name}({params}) {result} {{\n{body}}}\n")
    }
}

fn statements(source: &[Statement], depth: usize) -> String {
    let indent = "\t".repeat(depth);
    let lines = source.iter().map(|statement| match statement {
        Statement::Var { name, ty, init } => format!("{indent}var {name} {ty} = {init}\n"),
        Statement::Discard(name) => format!("{indent}_ = {name}\n"),
        Statement::Return(value) => format!("{indent}return {value}\n"),
        Statement::If {
            condition,
            then,
            otherwise,
        } => {
            let then = statements(then, depth + 1);
            let otherwise = statements(otherwise, depth + 1);
            format!("{indent}if {condition} {{\n{then}{indent}}} else {{\n{otherwise}{indent}}}\n")
        }
    });
    lines.collect()
}

impl Display for Type {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Type::Bool => "bool",
            Type::Integer(Integer::I8) => "int8",
            Type::Integer(Integer::I16) => "int16",
            Type::Integer(Integer::I32) => "int32",
            Type::Integer(Integer::I64) => "int64",
            Type::Integer(Integer::Isize) => "int",
            Type::Integer(Integer::U8) => "uint8",
            Type::Integer(Integer::U16) => "uint16",
            Type::Integer(Integer::U32) => "uint32",
            Type::Integer(Integer::U64) => "uint64",
            Type::Integer(Integer::Usize) => "uint",
        })
    }
}

impl Display for Operator {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Operator::Logical(Logical::And) => "&&",
            Operator::Logical(Logical::Or) => "||",
            Operator::Equality(Equality::Equal) => "==",
            Operator::Equality(Equality::NotEqual) => "!=",
            Operator::Ordering(Ordering::Less) => "<",
            Operator::Ordering(Ordering::LessEqual) => "<=",
            Operator::Ordering(Ordering::Greater) => ">",
            Operator::Ordering(Ordering::GreaterEqual) => ">=",
        })
    }
}

impl Expr {
    fn precedence(&self) -> u8 {
        match self {
            Expr::Binary { operator, .. } => match operator {
                Operator::Logical(Logical::Or) => 1,
                Operator::Logical(Logical::And) => 2,
                Operator::Equality(_) | Operator::Ordering(_) => 3,
            },
            Expr::Literal(_) | Expr::Name(_) | Expr::Not(_) | Expr::Call { .. } => 4,
        }
    }

    fn bound_at_least(&self, precedence: u8) -> String {
        if self.precedence() < precedence {
            format!("({self})")
        } else {
            self.to_string()
        }
    }
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Expr::Literal(text) | Expr::Name(text) => f.write_str(text),
            Expr::Not(operand) => write!(f, "!{}", operand.bound_at_least(4)),
            Expr::Binary {
                operator,
                left,
                right,
            } => {
                let precedence = self.precedence();
                let left = left.bound_at_least(precedence);
                let right = right.bound_at_least(precedence + 1);
                write!(f, "{left} {operator} {right}")
            }
            Expr::Call { function, args } => {
                let args: Vec<String> = args.iter().map(Expr::to_string).collect();
                write!(f, "{function}({})", args.join(", "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_display_with_each_type_then_returns_go_type_of_same_width() {
        let cases = [
            (Type::Bool, "bool"),
            (Type::Integer(Integer::I8), "int8"),
            (Type::Integer(Integer::I16), "int16"),
            (Type::Integer(Integer::I32), "int32"),
            (Type::Integer(Integer::I64), "int64"),
            (Type::Integer(Integer::Isize), "int"),
            (Type::Integer(Integer::U8), "uint8"),
            (Type::Integer(Integer::U16), "uint16"),
            (Type::Integer(Integer::U32), "uint32"),
            (Type::Integer(Integer::U64), "uint64"),
            (Type::Integer(Integer::Usize), "uint"),
        ];
        for (ty, expected) in cases {
            assert_eq!(ty.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_each_operator_then_returns_go_operator() {
        let cases = [
            (Operator::Logical(Logical::And), "a && b"),
            (Operator::Logical(Logical::Or), "a || b"),
            (Operator::Equality(Equality::Equal), "a == b"),
            (Operator::Equality(Equality::NotEqual), "a != b"),
            (Operator::Ordering(Ordering::Less), "a < b"),
            (Operator::Ordering(Ordering::LessEqual), "a <= b"),
            (Operator::Ordering(Ordering::Greater), "a > b"),
            (Operator::Ordering(Ordering::GreaterEqual), "a >= b"),
        ];
        for (operator, expected) in cases {
            let left = Box::new(Expr::Name("a".to_string()));
            let right = Box::new(Expr::Name("b".to_string()));
            let expr = Expr::Binary {
                operator,
                left,
                right,
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_nested_binary_then_returns_needed_parentheses() {
        let cases = [
            (
                Operator::Logical(Logical::And),
                Operator::Logical(Logical::Or),
                "(a || b) && (a || b)",
            ),
            (
                Operator::Logical(Logical::Or),
                Operator::Logical(Logical::And),
                "a && b || a && b",
            ),
            (
                Operator::Logical(Logical::And),
                Operator::Logical(Logical::And),
                "a && b && (a && b)",
            ),
        ];
        for (outer, inner, expected) in cases {
            let [left, right] = [(); 2].map(|()| {
                Box::new(Expr::Binary {
                    operator: inner,
                    left: Box::new(Expr::Name("a".to_string())),
                    right: Box::new(Expr::Name("b".to_string())),
                })
            });
            let expr = Expr::Binary {
                operator: outer,
                left,
                right,
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_not_then_returns_operand_bound_tighter() {
        let less = Expr::Binary {
            operator: Operator::Ordering(Ordering::Less),
            left: Box::new(Expr::Name("a".to_string())),
            right: Box::new(Expr::Literal("1".to_string())),
        };
        let call = Expr::Call {
            function: "F".to_string(),
            args: vec![Expr::Name("a".to_string()), Expr::Literal("1".to_string())],
        };
        assert_eq!(Expr::Not(Box::new(less)).to_string(), "!(a < 1)");
        assert_eq!(Expr::Not(Box::new(call)).to_string(), "!F(a, 1)");
    }
}
