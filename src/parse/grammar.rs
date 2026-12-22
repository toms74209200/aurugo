use std::convert::identity;

use crate::parse::combinator::{
    Input, Parsed, chain, either, expecting, many, map, nested, optional, separated, sequence,
};
use crate::parse::token::{enclosed, end, integer, keyword, line, name, symbol};
use crate::primitive::{Arithmetic, Division, Equality, Logical, Operator, Ordering};
use crate::syntax::{Block, Expr, Function, Kind, Let, Parameter};

pub(crate) fn file(input: Input<'_>) -> Parsed<'_, Vec<Function>> {
    let end = expecting("a function", end);
    sequence((many(function), end), |(functions, _)| functions)(input)
}

fn function(input: Input<'_>) -> Parsed<'_, Function> {
    let scope = either((keyword("crate"), keyword("super"), keyword("self")));
    let scope = expecting("crate, super or self", scope);
    let visibility = sequence(
        (keyword("pub"), optional(enclosed("(", scope, ")"))),
        |_| (),
    );
    let parameter = sequence((name, symbol(":"), name), |(name, _, ty)| Parameter {
        name,
        ty,
    });
    let parameters = enclosed("(", separated(parameter, symbol(",")), ")");
    let function = sequence(
        (
            optional(visibility),
            keyword("fn"),
            name,
            parameters,
            symbol("->"),
            name,
            block,
        ),
        |(_, _, name, parameters, _, result, body)| Function {
            name,
            parameters,
            result,
            body,
        },
    );
    expecting("a function", function)(input)
}

fn block(input: Input<'_>) -> Parsed<'_, Block> {
    let ty = sequence((symbol(":"), name), |(_, ty)| ty);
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
    let value = map(either((whole, expr)), Box::new);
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
            nested(expr),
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
        unary,
        many(sequence((multiplying, unary), identity)),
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

fn unary(input: Input<'_>) -> Parsed<'_, Expr> {
    let not = sequence((symbol("!"), nested(unary)), |(_, operand)| {
        Kind::Not(Box::new(operand))
    });
    let negative = sequence((symbol("-"), nested(unary)), |(_, operand)| {
        Kind::Negative(Box::new(operand))
    });
    let arguments = enclosed("(", separated(expr, symbol(",")), ")");
    let named = sequence(
        (name, optional(arguments)),
        |(name, arguments)| match arguments {
            Some(arguments) => Kind::Call {
                function: name.text,
                arguments,
            },
            None => Kind::Local(name.text),
        },
    );
    let kind = either((
        not,
        negative,
        map(keyword("true"), |()| Kind::Bool(true)),
        map(keyword("false"), |()| Kind::Bool(false)),
        integer,
        with_block,
        named,
    ));
    let located = sequence((line, kind), |(line, kind)| Expr { line, kind });
    let any = either((enclosed("(", expr, ")"), located));
    expecting("an expression", any)(input)
}
