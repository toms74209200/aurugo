use crate::parse::combinator::{
    Input, Parsed, after, before, both, chain, either, expecting, many, map, optional, separated,
};
use crate::parse::token::{integer, keyword, line, name, symbol};
use crate::primitive::{Equality, Logical, Operator, Ordering};
use crate::syntax::{Block, Expr, Function, Kind, Let, Parameter, Tail};

pub(crate) fn function(input: Input<'_>) -> Parsed<'_, Function> {
    let scope = either(keyword("crate"), either(keyword("super"), keyword("self")));
    let restriction = after(symbol("("), before(scope, symbol(")")));
    let visibility = optional(both(keyword("pub"), optional(restriction)));
    let parameter = map(both(name, after(symbol(":"), name)), |(name, ty)| {
        Parameter { name, ty }
    });
    let parameters = after(
        symbol("("),
        before(separated(parameter, symbol(",")), symbol(")")),
    );
    let start = after(visibility, after(keyword("fn"), name));
    let signature = both(both(start, parameters), after(symbol("->"), name));
    let function = map(
        both(signature, block),
        |(((name, parameters), result), body)| Function {
            name,
            parameters,
            result,
            body,
        },
    );
    expecting("a function", function)(input)
}

fn block(input: Input<'_>) -> Parsed<'_, Block> {
    let ty = optional(after(symbol(":"), name));
    let init = after(symbol("="), before(expr, symbol(";")));
    let binding = map(
        both(after(keyword("let"), name), both(ty, init)),
        |(name, (ty, init))| Let { name, ty, init },
    );
    let body = map(both(many(binding), tail), |(lets, tail)| Block {
        lets,
        tail,
    });
    after(symbol("{"), before(body, symbol("}")))(input)
}

fn tail(input: Input<'_>) -> Parsed<'_, Tail> {
    either(condition, map(expr, Tail::Value))(input)
}

fn condition(input: Input<'_>) -> Parsed<'_, Tail> {
    let chained = map(condition, |tail| Block {
        lets: Vec::new(),
        tail,
    });
    let otherwise = after(keyword("else"), either(chained, block));
    let branches = both(both(expr, block), otherwise);
    map(
        after(keyword("if"), branches),
        |((condition, then), otherwise)| Tail::If {
            condition,
            then: Box::new(then),
            otherwise: Box::new(otherwise),
        },
    )(input)
}

fn binary(left: Expr, operator: Operator, right: Expr) -> Expr {
    let line = left.line;
    let kind = Kind::Binary {
        operator,
        left: Box::new(left),
        right: Box::new(right),
    };
    Expr { line, kind }
}

fn expr(input: Input<'_>) -> Parsed<'_, Expr> {
    let operator = |text, operator| map(symbol(text), move |()| operator);
    let equality = either(
        operator("==", Operator::Equality(Equality::Equal)),
        operator("!=", Operator::Equality(Equality::NotEqual)),
    );
    let less = either(
        operator("<=", Operator::Ordering(Ordering::LessEqual)),
        operator("<", Operator::Ordering(Ordering::Less)),
    );
    let greater = either(
        operator(">=", Operator::Ordering(Ordering::GreaterEqual)),
        operator(">", Operator::Ordering(Ordering::Greater)),
    );
    let comparing = either(equality, either(less, greater));
    let comparison = map(
        both(unary, optional(both(comparing, unary))),
        |(left, compared)| match compared {
            Some((operator, right)) => binary(left, operator, right),
            None => left,
        },
    );
    let conjunction = chain(
        comparison,
        operator("&&", Operator::Logical(Logical::And)),
        binary,
    );
    let disjunction = chain(
        conjunction,
        operator("||", Operator::Logical(Logical::Or)),
        binary,
    );
    disjunction(input)
}

fn unary(input: Input<'_>) -> Parsed<'_, Expr> {
    let not = map(after(symbol("!"), unary), |operand| {
        Kind::Not(Box::new(operand))
    });
    let negative = map(after(symbol("-"), unary), |operand| {
        Kind::Negative(Box::new(operand))
    });
    let prefixed = map(both(line, either(not, negative)), |(line, kind)| Expr {
        line,
        kind,
    });
    either(prefixed, primary)(input)
}

fn primary(input: Input<'_>) -> Parsed<'_, Expr> {
    let truth = either(
        map(keyword("true"), |()| Kind::Bool(true)),
        map(keyword("false"), |()| Kind::Bool(false)),
    );
    let arguments = after(
        symbol("("),
        before(separated(expr, symbol(",")), symbol(")")),
    );
    let named = map(
        both(name, optional(arguments)),
        |(name, arguments)| match arguments {
            Some(arguments) => Kind::Call {
                function: name.text,
                arguments,
            },
            None => Kind::Local(name.text),
        },
    );
    let kind = either(truth, either(integer, named));
    let atom = map(both(line, kind), |(line, kind)| Expr { line, kind });
    let nested = after(symbol("("), before(expr, symbol(")")));
    expecting("an expression", either(nested, atom))(input)
}
