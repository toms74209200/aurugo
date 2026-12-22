use std::convert::identity;

use crate::parse::combinator::{
    Input, Parsed, Parser, chain, either, expecting, many, map, nested, optional, separated,
    sequence,
};
use crate::parse::token::{
    enclosed, end, integer, keyword, lifetime, line, name, string, symbol, word,
};
use crate::primitive::{Arithmetic, Division, Equality, Logical, Operator, Ordering};
use crate::syntax::{
    Block, Content, Definition, Expr, Field, Fields, File, Function, Kind, Let, Name, Parameter,
    Path, Type, Variant,
};

enum Item {
    Definition(Definition),
    Function(Function),
}

pub(crate) fn file(input: Input<'_>) -> Parsed<'_, File> {
    let kind = either((
        map(definition, Item::Definition),
        map(function, Item::Function),
    ));
    let kind = expecting("a function, a struct or an enum", kind);
    let plain = sequence((optional(visibility), kind), |(_, item)| item);
    let derived = sequence(
        (
            derive,
            many(derive),
            optional(visibility),
            expecting("a struct or an enum", definition),
        ),
        |(first, more, _, definition)| {
            let derives = std::iter::once(first).chain(more).flatten().collect();
            Item::Definition(Definition {
                derives,
                ..definition
            })
        },
    );
    let item = either((derived, plain));
    let end = expecting("a function, a struct or an enum", end);
    sequence((many(item), end), |(items, _)| {
        let file = File {
            definitions: Vec::new(),
            functions: Vec::new(),
        };
        items.into_iter().fold(file, |mut file, item| {
            match item {
                Item::Definition(definition) => file.definitions.push(definition),
                Item::Function(function) => file.functions.push(function),
            }
            file
        })
    })(input)
}

fn derive(input: Input<'_>) -> Parsed<'_, Vec<Name>> {
    let traits = enclosed("(", separated(name, symbol(",")), ")");
    let derive = sequence((word("derive"), traits), |(_, traits)| traits);
    let attribute = sequence((symbol("#"), enclosed("[", derive, "]")), |(_, traits)| {
        traits
    });
    attribute(input)
}

fn visibility(input: Input<'_>) -> Parsed<'_, ()> {
    let scope = either((keyword("crate"), keyword("super"), keyword("self")));
    let scope = expecting("crate, super or self", scope);
    let visibility = sequence(
        (keyword("pub"), optional(enclosed("(", scope, ")"))),
        |_| (),
    );
    visibility(input)
}

fn definition(input: Input<'_>) -> Parsed<'_, Definition> {
    let build = |(_, name, content)| Definition {
        derives: Vec::new(),
        name,
        content,
    };
    let fields = map(expecting("named fields", named_fields), Content::Struct);
    let variants = enclosed("{", separated(variant, symbol(",")), "}");
    let variants = map(variants, Content::Enum);
    let definition = either((
        sequence((keyword("struct"), name, fields), build),
        sequence((keyword("enum"), name, variants), build),
    ));
    definition(input)
}

fn variant(input: Input<'_>) -> Parsed<'_, Variant> {
    let types = enclosed("(", separated(ty, symbol(",")), ")");
    let fields = either((map(types, Fields::Tuple), map(named_fields, Fields::Named)));
    let variant = sequence((name, optional(fields)), |(name, fields)| {
        let fields = fields.unwrap_or(Fields::Unit);
        Variant { name, fields }
    });
    variant(input)
}

fn named_fields(input: Input<'_>) -> Parsed<'_, Vec<Field>> {
    let field = sequence(
        (optional(visibility), name, symbol(":"), ty),
        |(_, name, _, ty)| Field { name, ty },
    );
    enclosed("{", separated(field, symbol(",")), "}")(input)
}

fn function(input: Input<'_>) -> Parsed<'_, Function> {
    let parameter = sequence((name, symbol(":"), ty), |(name, _, ty)| Parameter {
        name,
        ty,
    });
    let parameters = enclosed("(", separated(parameter, symbol(",")), ")");
    let function = sequence(
        (keyword("fn"), name, parameters, symbol("->"), ty, block),
        |(_, name, parameters, _, result, body)| Function {
            name,
            parameters,
            result,
            body,
        },
    );
    function(input)
}

fn ty(input: Input<'_>) -> Parsed<'_, Type> {
    let reference = sequence((symbol("&"), optional(lifetime), name), |(_, _, name)| {
        Type::Reference(name)
    });
    either((reference, map(name, Type::Value)))(input)
}

fn block(input: Input<'_>) -> Parsed<'_, Block> {
    let ty = sequence((symbol(":"), ty), |(_, ty)| ty);
    let binding = sequence(
        (
            keyword("let"),
            name,
            optional(ty),
            symbol("="),
            expr,
            symbol(";"),
        ),
        |(_, name, ty, _, init, _)| Let { name, ty, init },
    );
    let whole = sequence((line, with_block), |(line, kind)| Expr { line, kind });
    let value = map(either((members(whole), expr)), Box::new);
    let inside = sequence((many(binding), value), |(lets, value)| Block {
        lets,
        value,
    });
    enclosed("{", inside, "}")(input)
}

fn with_block(input: Input<'_>) -> Parsed<'_, Kind> {
    either((condition, map(block, Kind::Block)))(input)
}

fn condition(input: Input<'_>) -> Parsed<'_, Kind> {
    let chained = sequence((line, condition), |(line, kind)| Block {
        lets: Vec::new(),
        value: Box::new(Expr { line, kind }),
    });
    let condition = sequence(
        (
            keyword("if"),
            nested(expr_before_block),
            block,
            keyword("else"),
            nested(either((chained, block))),
        ),
        |(_, condition, then, _, otherwise)| Kind::If {
            condition: Box::new(condition),
            then,
            otherwise,
        },
    );
    condition(input)
}

fn expr(input: Input<'_>) -> Parsed<'_, Expr> {
    operators(named, input)
}

fn expr_before_block(input: Input<'_>) -> Parsed<'_, Expr> {
    operators(named_before_block, input)
}

type Rule<T> = for<'a> fn(Input<'a>) -> Parsed<'a, T>;

fn named(input: Input<'_>) -> Parsed<'_, Kind> {
    let values = either((map(values, Fields::Named), map(arguments, Fields::Tuple)));
    with_name(values)(input)
}

fn named_before_block(input: Input<'_>) -> Parsed<'_, Kind> {
    with_name(map(arguments, Fields::Tuple))(input)
}

fn with_name<'a>(values: impl Parser<'a, Fields<Expr, (Name, Expr)>>) -> impl Parser<'a, Kind> {
    let variant = sequence((symbol("::"), name), |(_, variant)| variant);
    let parts = (name, optional(variant), optional(values));
    sequence(parts, |(name, variant, values)| {
        let fields = values.unwrap_or(Fields::Unit);
        if let Some(variant) = variant {
            let definition = name;
            let path = Path {
                definition,
                variant,
            };
            return Kind::Variant { path, fields };
        }
        let name = name.text;
        match fields {
            Fields::Unit => Kind::Local(name),
            Fields::Tuple(arguments) => Kind::Call {
                function: name,
                arguments,
            },
            Fields::Named(fields) => Kind::Struct { name, fields },
        }
    })
}

fn operators(named: Rule<Kind>, input: Input<'_>) -> Parsed<'_, Expr> {
    let unary = |input| unary(named, input);
    let and = map(symbol("&&"), |()| Operator::Logical(Logical::And));
    let or = map(symbol("||"), |()| Operator::Logical(Logical::Or));
    let equality = |equality| move |()| Operator::Equality(equality);
    let ordering = |ordering| move |()| Operator::Ordering(ordering);
    let comparing = either((
        map(symbol("=="), equality(Equality::Equal)),
        map(symbol("!="), equality(Equality::NotEqual)),
        map(symbol("<"), ordering(Ordering::Less)),
        map(symbol("<="), ordering(Ordering::LessEqual)),
        map(symbol(">"), ordering(Ordering::Greater)),
        map(symbol(">="), ordering(Ordering::GreaterEqual)),
    ));
    let binary = |left: Expr, (operator, right)| Expr {
        line: left.line,
        kind: Kind::Binary {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        },
    };
    let multiplying = either((
        map(symbol("*"), |()| Arithmetic::Multiply),
        map(symbol("/"), |()| Arithmetic::Divide(Division::Quotient)),
        map(symbol("%"), |()| Arithmetic::Divide(Division::Remainder)),
    ));
    let adding = either((
        map(symbol("+"), |()| Arithmetic::Add),
        map(symbol("-"), |()| Arithmetic::Subtract),
    ));
    let calculation = |left: Expr, (operator, right)| Expr {
        line: left.line,
        kind: Kind::Arithmetic {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        },
    };
    let product = chain(
        &unary,
        many(sequence((multiplying, &unary), identity)),
        calculation,
    );
    let sum = chain(
        &product,
        many(sequence((adding, &product), identity)),
        calculation,
    );
    let comparison = chain(
        &sum,
        optional(sequence((comparing, &sum), identity)),
        binary,
    );
    let conjunction = chain(
        &comparison,
        many(sequence((and, &comparison), identity)),
        binary,
    );
    let disjunction = chain(
        &conjunction,
        many(sequence((or, &conjunction), identity)),
        binary,
    );
    disjunction(input)
}

fn unary(named: Rule<Kind>, input: Input<'_>) -> Parsed<'_, Expr> {
    let operand = || nested(|input| unary(named, input));
    let prefixed = either((
        sequence((symbol("!"), operand()), |(_, operand)| {
            Kind::Not(Box::new(operand))
        }),
        sequence((symbol("-"), operand()), |(_, operand)| {
            Kind::Negative(Box::new(operand))
        }),
        sequence((symbol("&"), operand()), |(_, operand)| {
            Kind::Borrow(Box::new(operand))
        }),
        sequence((symbol("*"), operand()), |(_, operand)| {
            Kind::Dereference(Box::new(operand))
        }),
    ));
    let kind = either((
        map(keyword("true"), |()| Kind::Bool(true)),
        map(keyword("false"), |()| Kind::Bool(false)),
        integer,
        string,
        with_block,
        named,
    ));
    let prefixed = sequence((line, prefixed), |(line, kind)| Expr { line, kind });
    let located = sequence((line, kind), |(line, kind)| Expr { line, kind });
    let value = members(either((enclosed("(", expr, ")"), located)));
    expecting("an expression", either((prefixed, value)))(input)
}

fn members<'a>(receiver: impl Parser<'a, Expr>) -> impl Parser<'a, Expr> {
    let member = sequence(
        (symbol("."), name, optional(arguments)),
        |(_, name, arguments)| (name, arguments),
    );
    chain(receiver, many(member), |receiver, (name, arguments)| {
        let line = receiver.line;
        let receiver = Box::new(receiver);
        let kind = match arguments {
            Some(arguments) => Kind::Method {
                receiver,
                method: name,
                arguments,
            },
            None => Kind::Field {
                receiver,
                field: name,
            },
        };
        Expr { line, kind }
    })
}

fn values(input: Input<'_>) -> Parsed<'_, Vec<(Name, Expr)>> {
    let value = sequence((symbol(":"), expr), |(_, value)| value);
    let field = sequence((name, optional(value)), |(name, value)| {
        let variable = || Expr {
            line: name.line,
            kind: Kind::Local(name.text.clone()),
        };
        let value = value.unwrap_or_else(variable);
        (name, value)
    });
    enclosed("{", separated(field, symbol(",")), "}")(input)
}

fn arguments(input: Input<'_>) -> Parsed<'_, Vec<Expr>> {
    enclosed("(", separated(expr, symbol(",")), ")")(input)
}
