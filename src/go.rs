use std::collections::BTreeSet;
use std::fmt::{Display, Formatter, Result};

use crate::names::{ItemName, LocalName, PackageName};
use crate::primitive::{
    Arithmetic, Division, Equality, Integer, Logical, Operator, Ordering, Sign, Type,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct File {
    pub(crate) package: PackageName,
    pub(crate) functions: Vec<Function>,
    pub(crate) helpers: BTreeSet<Helper>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Helper {
    Calculate(Arithmetic),
    Negate,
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
    Division {
        operator: Division,
        dividend: Box<Expr>,
        divisor: Divisor,
    },
    Call {
        callee: Callee,
        arguments: Vec<Expr>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Callee {
    Item(ItemName),
    Helper {
        helper: Helper,
        type_argument: Option<Type>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Divisor {
    sign: Sign,
    magnitude: u128,
}

impl Divisor {
    pub(crate) fn new(sign: Sign, magnitude: u128) -> Option<Self> {
        match (sign, magnitude) {
            (_, 0) | (Sign::Negative, 1) => None,
            _ => Some(Divisor { sign, magnitude }),
        }
    }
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
        if !self.helpers.is_empty() {
            f.write_str(INTEGER_CONSTRAINT)?;
        }
        self.helpers
            .iter()
            .try_for_each(|helper| write!(f, "{helper}"))
    }
}

const INTEGER_CONSTRAINT: &str = "
type integer interface {
	int | int8 | int16 | int32 | int64 | uint | uint8 | uint16 | uint32 | uint64
}
";

impl Display for Helper {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(match self {
            Helper::Calculate(Arithmetic::Add) => {
                r#"
// add returns a + b, or panics if T cannot hold it.
func add[T integer](a, b T) T {
	sum := a + b
	if (sum < a) != (b < 0) {
		panic("attempt to add with overflow")
	}
	return sum
}
"#
            }
            Helper::Calculate(Arithmetic::Subtract) => {
                r#"
// sub returns a - b, or panics if T cannot hold it.
func sub[T integer](a, b T) T {
	difference := a - b
	if (difference > a) != (b < 0) {
		panic("attempt to subtract with overflow")
	}
	return difference
}
"#
            }
            Helper::Calculate(Arithmetic::Multiply) => {
                r#"
// mul returns a * b, or panics if T cannot hold it.
func mul[T integer](a, b T) T {
	product := a * b
	if b != 0 && (product/b != a || a < 0 && b < 0 && product < 0) {
		panic("attempt to multiply with overflow")
	}
	return product
}
"#
            }
            Helper::Calculate(Arithmetic::Divide(Division::Quotient)) => {
                r#"
// div returns a / b, or panics if b is 0 or T cannot hold the result.
func div[T integer](a, b T) T {
	quotient := a / b
	if a < 0 && b < 0 && quotient < 0 {
		panic("attempt to divide with overflow")
	}
	return quotient
}
"#
            }
            Helper::Calculate(Arithmetic::Divide(Division::Remainder)) => {
                r#"
// rem returns a % b, or panics if b is 0 or T cannot hold a / b.
func rem[T integer](a, b T) T {
	if a < 0 && b < 0 && a/b < 0 {
		panic("attempt to calculate the remainder with overflow")
	}
	return a % b
}
"#
            }
            Helper::Negate => {
                r#"
// neg returns -a, or panics if T cannot hold it.
func neg[T integer](a T) T {
	if a < 0 && -a < 0 {
		panic("attempt to negate with overflow")
	}
	return -a
}
"#
            }
        })
    }
}

impl Display for Callee {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let (helper, type_argument) = match self {
            Callee::Item(name) => return write!(f, "{name}"),
            Callee::Helper {
                helper,
                type_argument,
            } => (helper, type_argument),
        };
        let name = match helper {
            Helper::Calculate(Arithmetic::Add) => "add",
            Helper::Calculate(Arithmetic::Subtract) => "sub",
            Helper::Calculate(Arithmetic::Multiply) => "mul",
            Helper::Calculate(Arithmetic::Divide(Division::Quotient)) => "div",
            Helper::Calculate(Arithmetic::Divide(Division::Remainder)) => "rem",
            Helper::Negate => "neg",
        };
        match type_argument {
            Some(ty) => write!(f, "{name}[{ty}]"),
            None => f.write_str(name),
        }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spacing {
    Wide,
    Tight,
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        self.write(f, Precedence::Lowest, Spacing::Wide)
    }
}

impl Expr {
    fn write(&self, f: &mut Formatter<'_>, context: Precedence, spacing: Spacing) -> Result {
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
                operand.write(f, Precedence::Unary, spacing)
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
                left.write(f, precedence, Spacing::Tight)?;
                write!(f, " {symbol} ")?;
                right.write(f, tighter, Spacing::Tight)
            }
            Expr::Division {
                operator,
                dividend,
                divisor: Divisor { sign, magnitude },
            } => {
                let around_dividend = match **dividend {
                    Expr::Division { .. } => spacing,
                    _ => Spacing::Tight,
                };
                dividend.write(f, Precedence::Unary, around_dividend)?;
                let symbol = match (operator, spacing) {
                    (Division::Quotient, Spacing::Wide) => " / ",
                    (Division::Quotient, Spacing::Tight) => "/",
                    (Division::Remainder, Spacing::Wide) => " % ",
                    (Division::Remainder, Spacing::Tight) => "%",
                };
                let (sign, magnitude) = (*sign, *magnitude);
                write!(f, "{symbol}{}", Expr::Integer { sign, magnitude })
            }
            Expr::Call { callee, arguments } => {
                let spacing = match arguments.len() {
                    0 | 1 => spacing,
                    _ => Spacing::Tight,
                };
                write!(f, "{callee}(")?;
                for (index, argument) in arguments.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    argument.write(f, Precedence::Lowest, spacing)?;
                }
                f.write_str(")")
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
                callee: Callee::Item(ItemName::from("Called")),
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
            helpers: BTreeSet::new(),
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

    #[test]
    fn when_divisor_with_literals_then_returns_none_where_go_could_panic() {
        let cases = [
            (Sign::Positive, 0, false),
            (Sign::Negative, 0, false),
            (Sign::Negative, 1, false),
            (Sign::Positive, 1, true),
            (Sign::Negative, 2, true),
        ];
        for (sign, magnitude, divides) in cases {
            let divisor = Divisor::new(sign, magnitude);
            assert_eq!(divisor.is_some(), divides, "{sign:?} {magnitude}");
        }
    }

    #[test]
    fn when_display_with_division_then_returns_the_spaces_of_gofmt() {
        let halved = |operator, dividend| Expr::Division {
            operator,
            dividend: Box::new(dividend),
            divisor: Divisor::new(Sign::Negative, 2).unwrap(),
        };
        let local = || Expr::Local(LocalName::new("a", &[]));
        let half = || halved(Division::Quotient, local());
        let called = |arguments| Expr::Call {
            callee: Callee::Item(ItemName::from("F")),
            arguments,
        };
        let equal = Expr::Binary {
            operator: Operator::Equality(Equality::Equal),
            left: Box::new(half()),
            right: Box::new(halved(Division::Remainder, half())),
        };
        let cases = [
            (half(), "a / -2"),
            (halved(Division::Remainder, half()), "a / -2 % -2"),
            (equal, "a/-2 == a/-2%-2"),
            (called(vec![half()]), "F(a / -2)"),
            (called(vec![half(), local()]), "F(a/-2, a)"),
            (
                halved(Division::Remainder, called(vec![half()])),
                "F(a/-2) % -2",
            ),
            (Expr::Not(Box::new(called(vec![half()]))), "!F(a / -2)"),
        ];
        for (expr, expected) in cases {
            assert_eq!(expr.to_string(), expected);
        }
    }

    #[test]
    fn when_display_with_helpers_then_returns_the_definition_each_call_needs() {
        let cases = [
            (Helper::Calculate(Arithmetic::Add), "add"),
            (Helper::Calculate(Arithmetic::Subtract), "sub"),
            (Helper::Calculate(Arithmetic::Multiply), "mul"),
            (
                Helper::Calculate(Arithmetic::Divide(Division::Quotient)),
                "div",
            ),
            (
                Helper::Calculate(Arithmetic::Divide(Division::Remainder)),
                "rem",
            ),
            (Helper::Negate, "neg"),
        ];
        for (helper, name) in cases {
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let file = File {
                package: package.parse().unwrap(),
                functions: vec![],
                helpers: BTreeSet::from([helper]),
            };
            let text = file.to_string();
            let functions = text.lines().filter(|line| line.starts_with("func "));
            let names: Vec<_> = functions
                .filter_map(|line| line.split('[').next())
                .collect();
            assert_eq!(names, [format!("func {name}")]);
            assert!(text.contains("\ntype integer interface {\n"), "{text}");

            let byte = Type::Integer(Integer::U8);
            for (type_argument, expected) in [
                (None, format!("{name}()")),
                (Some(byte), format!("{name}[uint8]()")),
            ] {
                let call = Expr::Call {
                    callee: Callee::Helper {
                        helper,
                        type_argument,
                    },
                    arguments: vec![],
                };
                assert_eq!(call.to_string(), expected);
            }
        }
    }
}
