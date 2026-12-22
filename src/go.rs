use std::fmt::{Display, Formatter, Result};

use crate::names::{ItemName, LocalName, PackageName};
use crate::primitive::{Equality, Integer, Logical, Operator, Ordering, Sign, Type};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct File {
    pub(crate) package: PackageName,
    pub(crate) functions: Vec<Function>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Function {
    pub(crate) name: ItemName,
    pub(crate) parameters: Vec<(LocalName, Type)>,
    pub(crate) result: Type,
    pub(crate) body: Vec<Statement>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Statement {
    Var {
        name: LocalName,
        ty: Type,
        init: Expr,
    },
    Discard(LocalName),
    Return(Expr),
    If {
        condition: Expr,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Expr {
    Bool(bool),
    Integer {
        sign: Sign,
        magnitude: u128,
    },
    Local(LocalName),
    Not(Box<Expr>),
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        function: ItemName,
        arguments: Vec<Expr>,
    },
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        writeln!(f, "package {}", self.package)?;
        for function in &self.functions {
            let parameters: Vec<String> = function
                .parameters
                .iter()
                .map(|(name, ty)| format!("{name} {ty}"))
                .collect();
            let parameters = parameters.join(", ");
            let Function { name, result, .. } = function;
            write!(f, "\nfunc {name}({parameters}) {result} {{\n")?;
            for statement in &function.body {
                statement.write(f, 1)?;
            }
            f.write_str("}\n")?;
        }
        Ok(())
    }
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

impl Statement {
    fn write(&self, f: &mut Formatter<'_>, depth: usize) -> Result {
        let indent = "\t".repeat(depth);
        match self {
            Statement::Var { name, ty, init } => writeln!(f, "{indent}var {name} {ty} = {init}"),
            Statement::Discard(name) => writeln!(f, "{indent}_ = {name}"),
            Statement::Return(value) => writeln!(f, "{indent}return {value}"),
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                writeln!(f, "{indent}if {condition} {{")?;
                for statement in then {
                    statement.write(f, depth + 1)?;
                }
                writeln!(f, "{indent}}} else {{")?;
                for statement in otherwise {
                    statement.write(f, depth + 1)?;
                }
                writeln!(f, "{indent}}}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Lowest,
    Or,
    And,
    Comparison,
    Unary,
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        self.write(f, Precedence::Lowest)
    }
}

impl Expr {
    fn write(&self, f: &mut Formatter<'_>, context: Precedence) -> Result {
        match self {
            Expr::Bool(value) => write!(f, "{value}"),
            Expr::Integer {
                sign: Sign::Positive,
                magnitude,
            } => write!(f, "{magnitude}"),
            Expr::Integer {
                sign: Sign::Negative,
                magnitude,
            } => write!(f, "-{magnitude}"),
            Expr::Local(name) => write!(f, "{name}"),
            Expr::Not(operand) => {
                f.write_str("!")?;
                operand.write(f, Precedence::Unary)
            }
            Expr::Binary {
                operator,
                left,
                right,
            } => {
                let (precedence, tighter, symbol) = match operator {
                    Operator::Logical(Logical::Or) => (Precedence::Or, Precedence::And, "||"),
                    Operator::Logical(Logical::And) => {
                        (Precedence::And, Precedence::Comparison, "&&")
                    }
                    Operator::Equality(equality) => {
                        let symbol = match equality {
                            Equality::Equal => "==",
                            Equality::NotEqual => "!=",
                        };
                        (Precedence::Comparison, Precedence::Unary, symbol)
                    }
                    Operator::Ordering(ordering) => {
                        let symbol = match ordering {
                            Ordering::Less => "<",
                            Ordering::LessEqual => "<=",
                            Ordering::Greater => ">",
                            Ordering::GreaterEqual => ">=",
                        };
                        (Precedence::Comparison, Precedence::Unary, symbol)
                    }
                };
                if precedence < context {
                    return write!(f, "({self})");
                }
                left.write(f, precedence)?;
                write!(f, " {symbol} ")?;
                right.write(f, tighter)
            }
            Expr::Call {
                function,
                arguments,
            } => {
                let arguments: Vec<String> = arguments.iter().map(Expr::to_string).collect();
                write!(f, "{function}({})", arguments.join(", "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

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
    fn when_display_with_each_literal_then_returns_go_literal() {
        let cases = [
            (Expr::Bool(true), "true"),
            (Expr::Bool(false), "false"),
            (
                Expr::Integer {
                    sign: Sign::Positive,
                    magnitude: u64::MAX.into(),
                },
                "18446744073709551615",
            ),
            (
                Expr::Integer {
                    sign: Sign::Negative,
                    magnitude: 1 << 63,
                },
                "-9223372036854775808",
            ),
        ];
        for (literal, expected) in cases {
            assert_eq!(literal.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_each_operator_then_returns_go_operator() {
        let cases = [
            (Operator::Logical(Logical::And), "true && false"),
            (Operator::Logical(Logical::Or), "true || false"),
            (Operator::Equality(Equality::Equal), "true == false"),
            (Operator::Equality(Equality::NotEqual), "true != false"),
            (Operator::Ordering(Ordering::Less), "true < false"),
            (Operator::Ordering(Ordering::LessEqual), "true <= false"),
            (Operator::Ordering(Ordering::Greater), "true > false"),
            (Operator::Ordering(Ordering::GreaterEqual), "true >= false"),
        ];
        for (operator, expected) in cases {
            let expr = Expr::Binary {
                operator,
                left: Box::new(Expr::Bool(true)),
                right: Box::new(Expr::Bool(false)),
            };
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_each_pair_of_precedences_then_returns_needed_parentheses() {
        let or = Operator::Logical(Logical::Or);
        let and = Operator::Logical(Logical::And);
        let equal = Operator::Equality(Equality::Equal);
        let less = Operator::Ordering(Ordering::Less);
        let cases = [
            (or, or, "true || true || (true || true)"),
            (or, and, "true && true || true && true"),
            (or, equal, "true == true || true == true"),
            (or, less, "true < true || true < true"),
            (and, or, "(true || true) && (true || true)"),
            (and, and, "true && true && (true && true)"),
            (and, equal, "true == true && true == true"),
            (and, less, "true < true && true < true"),
            (equal, or, "(true || true) == (true || true)"),
            (equal, and, "(true && true) == (true && true)"),
            (equal, equal, "true == true == (true == true)"),
            (equal, less, "true < true == (true < true)"),
            (less, or, "(true || true) < (true || true)"),
            (less, and, "(true && true) < (true && true)"),
            (less, equal, "true == true < (true == true)"),
            (less, less, "true < true < (true < true)"),
        ];
        for (outer, inner, expected) in cases {
            let [left, right] = [(); 2].map(|()| {
                Box::new(Expr::Binary {
                    operator: inner,
                    left: Box::new(Expr::Bool(true)),
                    right: Box::new(Expr::Bool(true)),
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
    fn when_display_with_not_then_returns_parentheses_around_binary_only() {
        let binary = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(Expr::Bool(true)),
            right: Box::new(Expr::Bool(false)),
        };
        let cases = [
            (binary, "!(true == false)"),
            (Expr::Not(Box::new(Expr::Bool(true))), "!!true"),
            (Expr::Bool(true), "!true"),
        ];
        for (operand, expected) in cases {
            assert_eq!(Expr::Not(Box::new(operand)).to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_call_then_returns_arguments_between_commas() {
        let random = RandomState::new().hash_one("local");
        let local = LocalName::new(&format!("local{random}"), &[]);
        let binary = Expr::Binary {
            operator: Operator::Logical(Logical::Or),
            left: Box::new(Expr::Bool(true)),
            right: Box::new(Expr::Local(local.clone())),
        };
        let cases = [
            (vec![], "Called()".to_string()),
            (
                vec![Expr::Local(local.clone()), binary],
                format!("Called({local}, true || {local})"),
            ),
        ];
        for (arguments, expected) in cases {
            let call = Expr::Call {
                function: ItemName::from("Called"),
                arguments,
            };
            assert_eq!(call.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_file_then_returns_each_statement_at_its_indent() {
        let package = format!("p{}", RandomState::new().hash_one("package"));
        let inner = Statement::If {
            condition: Expr::Local(LocalName::new("a", &[])),
            then: vec![Statement::Return(Expr::Bool(true))],
            otherwise: vec![Statement::Return(Expr::Bool(false))],
        };
        let outer = Statement::If {
            condition: Expr::Local(LocalName::new("b", &[])),
            then: vec![inner],
            otherwise: vec![
                Statement::Var {
                    name: LocalName::new("c", &[]),
                    ty: Type::Bool,
                    init: Expr::Bool(true),
                },
                Statement::Discard(LocalName::new("c", &[])),
                Statement::Return(Expr::Bool(true)),
            ],
        };
        let file = File {
            package: package.parse().unwrap(),
            functions: vec![
                Function {
                    name: ItemName::from("First"),
                    parameters: vec![
                        (LocalName::new("a", &[]), Type::Bool),
                        (LocalName::new("b", &[]), Type::Bool),
                    ],
                    result: Type::Bool,
                    body: vec![outer],
                },
                Function {
                    name: ItemName::from("Second"),
                    parameters: vec![],
                    result: Type::Bool,
                    body: vec![Statement::Return(Expr::Bool(true))],
                },
            ],
        };
        let expected = [
            &format!("package {package}"),
            "",
            "func First(a bool, b bool) bool {",
            "\tif b {",
            "\t\tif a {",
            "\t\t\treturn true",
            "\t\t} else {",
            "\t\t\treturn false",
            "\t\t}",
            "\t} else {",
            "\t\tvar c bool = true",
            "\t\t_ = c",
            "\t\treturn true",
            "\t}",
            "}",
            "",
            "func Second() bool {",
            "\treturn true",
            "}",
            "",
        ];
        assert_eq!(file.to_string(), expected.join("\n"));
    }
}
