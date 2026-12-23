use std::convert::identity;
use std::ops::ControlFlow;

use crate::at_least_one::AtLeastOne;
use crate::parse::combinator::{
    Input, Parsed, Parser, ahead, chain, either, expecting, many, map, nested, optional, separated,
    sequence, token, until_break,
};
use crate::parse::token::{
    enclosed, end, integer, keyword, label, lifetime, line, name, own, string, symbol, word,
};
use crate::primitive::{Arithmetic, Division, Equality, Limit, Logical, Operator, Ordering, Sign};
use crate::syntax::{
    Arm, AssociatedFunction, Block, Bound, BoundArgument, Bounded, Content, Definition, Elements,
    Expr, Field, FieldPatterns, Fields, File, Function, Generics, Implementation, Kind, Let,
    Listed, LoopForm, Name, NamedType, Over, Parameter, Path, Pattern, PatternForm, Receiver,
    Signature, Statement, Trait, Type, Variables, Variant,
};

enum Item {
    Use(Name),
    Definition(Definition),
    Trait(Trait),
    Implementation(Implementation),
    Function(Function),
}

pub(crate) fn file(input: Input<'_>) -> Parsed<'_, File> {
    let path = sequence((name, many(after_name)), Name::from);
    let used = sequence((keyword("use"), path, symbol(";")), |(_, path, _)| {
        Item::Use(path)
    });
    let kind = either((
        used,
        map(definition, Item::Definition),
        map(definition_of_trait, Item::Trait),
        map(implementation, Item::Implementation),
        map(function, Item::Function),
    ));
    let kind = expecting(
        "a function, a struct, an enum, a trait or an impl block",
        kind,
    );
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
    let end = expecting(
        "a function, a struct, an enum, a trait or an impl block",
        end,
    );
    sequence((many(item), end), |(items, _)| {
        let file = File {
            uses: Vec::new(),
            definitions: Vec::new(),
            traits: Vec::new(),
            implementations: Vec::new(),
            functions: Vec::new(),
        };
        items.into_iter().fold(file, |mut file, item| {
            match item {
                Item::Use(name) => file.uses.push(name),
                Item::Definition(definition) => file.definitions.push(definition),
                Item::Trait(defined) => file.traits.push(defined),
                Item::Implementation(implementation) => file.implementations.push(implementation),
                Item::Function(function) => file.functions.push(function),
            }
            file
        })
    })(input)
}

fn after_name(input: Input<'_>) -> Parsed<'_, Name> {
    sequence((symbol("::"), name), |(_, name)| name)(input)
}

impl From<(Name, Vec<Name>)> for Name {
    fn from((first, more): (Name, Vec<Name>)) -> Self {
        let more = more.into_iter().map(|name| name.text);
        let parts: Vec<String> = std::iter::once(first.text).chain(more).collect();
        Name {
            line: first.line,
            text: parts.join("::"),
        }
    }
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
    let build = |name, declared, conditions, content| Definition {
        derives: Vec::new(),
        name,
        generics: Generics::new(declared, conditions),
        content,
    };
    let fields = map(expecting("named fields", named_fields), Content::Struct);
    let variants = enclosed("{", separated(variant, symbol(",")), "}");
    let variants = map(variants, Content::Enum);
    let definition = either((
        sequence(
            (
                keyword("struct"),
                name,
                optional(type_parameters),
                optional(conditions),
                fields,
            ),
            |(_, name, declared, conditions, content)| build(name, declared, conditions, content),
        ),
        sequence(
            (
                keyword("enum"),
                name,
                optional(type_parameters),
                optional(conditions),
                variants,
            ),
            |(_, name, declared, conditions, content)| build(name, declared, conditions, content),
        ),
    ));
    definition(input)
}

fn lifetimes(input: Input<'_>) -> Parsed<'_, ()> {
    let outlived = sequence((symbol(":"), separated(lifetime, symbol("+"))), |(_, _)| ());
    let declared = sequence((lifetime, optional(outlived)), |(_, _)| ());
    let declared = expecting("a lifetime", declared);
    map(enclosed("<", separated(declared, symbol(",")), ">"), |_| ())(input)
}

fn listed_bounds(input: Input<'_>) -> Parsed<'_, Vec<Bound>> {
    let arguments = enclosed("<", separated(argument, symbol(",")), ">");
    let parts = (name, many(after_name), optional(arguments));
    let bound = sequence(parts, |(first, more, arguments)| {
        Some(Bound {
            name: (first, more).into(),
            arguments: arguments.unwrap_or_default(),
        })
    });
    let bound = either((map(lifetime, |()| None), bound));
    map(separated(bound, symbol("+")), |bounds| {
        bounds.into_iter().flatten().collect()
    })(input)
}

fn bounds(input: Input<'_>) -> Parsed<'_, Vec<Bound>> {
    sequence((symbol(":"), listed_bounds), |(_, bounds)| bounds)(input)
}

fn argument(input: Input<'_>) -> Parsed<'_, BoundArgument> {
    match input.tokens {
        [_, next, ..] if next.text == "=" => {
            let assigned = sequence((name, symbol("="), ty), |(name, _, ty)| {
                BoundArgument::Assigned(name, ty)
            });
            assigned(input)
        }
        _ => map(ty, BoundArgument::Type)(input),
    }
}

fn bounded(input: Input<'_>) -> Parsed<'_, Option<Bounded>> {
    let outlived = sequence((lifetime, optional(bounds)), |_| None);
    let bounded = sequence((name, optional(bounds)), |(name, bounds)| {
        let bounds = bounds.unwrap_or_default();
        Some(Bounded { name, bounds })
    });
    either((outlived, bounded))(input)
}

fn type_parameters(input: Input<'_>) -> Parsed<'_, Vec<Bounded>> {
    let parameters = enclosed("<", separated(bounded, symbol(",")), ">");
    map(parameters, |parameters| {
        parameters.into_iter().flatten().collect()
    })(input)
}

impl Generics {
    fn new(declared: Option<Vec<Bounded>>, conditions: Option<Vec<Bounded>>) -> Self {
        Generics {
            parameters: declared.unwrap_or_default(),
            conditions: conditions.unwrap_or_default(),
        }
    }
}

fn conditions(input: Input<'_>) -> Parsed<'_, Vec<Bounded>> {
    let conditions = (keyword("where"), separated(bounded, symbol(",")));
    let conditions = sequence(conditions, |(_, conditions)| {
        conditions.into_iter().flatten().collect()
    });
    conditions(input)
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

struct Head<P> {
    name: Name,
    generics: Generics,
    parameters: P,
    result: Option<Type>,
}

impl From<Head<Vec<WithBound>>> for Signature {
    fn from(head: Head<Vec<WithBound>>) -> Self {
        let (anonymous, parameters): (Vec<Option<Bounded>>, Vec<Parameter>) =
            head.parameters.into_iter().unzip();
        let Generics {
            parameters: named,
            conditions,
        } = head.generics;
        let anonymous = anonymous.into_iter().flatten();
        Signature {
            name: head.name,
            generics: Generics {
                parameters: named.into_iter().chain(anonymous).collect(),
                conditions,
            },
            parameters,
            result: head.result,
        }
    }
}

fn head<'a, P>(parameters: impl Parser<'a, P>) -> impl Parser<'a, Head<P>> {
    let result = sequence((symbol("->"), ty), |(_, result)| result);
    let parameters = enclosed("(", parameters, ")");
    sequence(
        (
            keyword("fn"),
            name,
            optional(type_parameters),
            parameters,
            optional(result),
            optional(conditions),
        ),
        |(_, name, declared, parameters, result, conditions)| Head {
            name,
            generics: Generics::new(declared, conditions),
            parameters,
            result,
        },
    )
}

type WithBound = (Option<Bounded>, Parameter);

enum ParameterType {
    Type(Type),
    Implementor(Vec<Bound>, fn(NamedType) -> Type),
}

fn parameter_type(input: Input<'_>) -> Parsed<'_, ParameterType> {
    let implementor = || sequence((keyword("impl"), listed_bounds), |(_, bounds)| bounds);
    match input.tokens {
        [first, second, ..] if first.text == "&" && second.text == "impl" => {
            let referred = sequence((symbol("&"), implementor()), |(_, bounds)| {
                ParameterType::Implementor(bounds, Type::Reference)
            });
            referred(input)
        }
        _ => {
            let owned = map(implementor(), |bounds| {
                ParameterType::Implementor(bounds, Type::Value)
            });
            either((owned, map(ty, ParameterType::Type)))(input)
        }
    }
}

impl ParameterType {
    fn declared(self, name: Name) -> WithBound {
        match self {
            ParameterType::Type(ty) => (None, Parameter { name, ty }),
            ParameterType::Implementor(bounds, ty) => {
                let written = bounds.iter().map(|bound| bound.name.text.as_str());
                let written = written.collect::<Vec<_>>().join(" + ");
                let anonymous = || Name {
                    line: name.line,
                    text: format!("{}: impl {written}", name.text),
                };
                let ty = ty(anonymous().into());
                let bounded = Bounded {
                    name: anonymous(),
                    bounds,
                };
                (Some(bounded), Parameter { name, ty })
            }
        }
    }
}

fn parameter(input: Input<'_>) -> Parsed<'_, WithBound> {
    let parts = (optional(keyword("mut")), name, symbol(":"), parameter_type);
    sequence(parts, |(_, name, _, ty)| ty.declared(name))(input)
}

fn function(input: Input<'_>) -> Parsed<'_, Function> {
    let parameters = separated(parameter, symbol(","));
    let function = sequence((head(parameters), block), |(head, body)| Function {
        signature: head.into(),
        body,
    });
    function(input)
}

fn definition_of_trait(input: Input<'_>) -> Parsed<'_, Trait> {
    let path = || sequence((name, many(after_name)), Name::from);
    let another = sequence((symbol("+"), path()), |(_, name)| name);
    let supertraits = sequence((symbol(":"), path(), many(another)), |(_, first, more)| {
        std::iter::once(first).chain(more).collect::<Vec<_>>()
    });
    let body = either((map(symbol(";"), |()| None), map(block, Some)));
    let functions = members(associated_function(body));
    let parts = (
        keyword("trait"),
        name,
        optional(lifetimes),
        optional(supertraits),
        functions,
    );
    let definition = sequence(parts, |(_, name, _, supertraits, functions)| Trait {
        name,
        supertraits: supertraits.unwrap_or_default(),
        functions,
    });
    definition(input)
}

fn implementation(input: Input<'_>) -> Parsed<'_, Implementation> {
    let assigned = (keyword("type"), name, symbol("="), ty, symbol(";"));
    let function = either((
        sequence(assigned, |_| None),
        map(
            sequence(
                (optional(visibility), associated_function(block)),
                |(_, function)| function,
            ),
            Some,
        ),
    ));
    let target = sequence((keyword("for"), named_type(identity)), |(_, of)| of);
    let implementation = sequence(
        (
            keyword("impl"),
            optional(type_parameters),
            named_type(identity),
            optional(target),
            optional(conditions),
            members(function),
        ),
        |(_, declared, first, target, conditions, functions)| {
            let (of, implemented) = match target {
                None => (first, None),
                Some(of) => (of, Some(first)),
            };
            Implementation {
                generics: Generics::new(declared, conditions),
                of,
                implemented,
                functions: functions.into_iter().flatten().collect(),
            }
        },
    );
    implementation(input)
}

fn members<'a, T>(member: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    let end = expecting("a function", symbol("}"));
    sequence(
        (symbol("{"), nested(many(member)), end),
        |(_, members, _)| members,
    )
}

enum First {
    Receiver(Receiver),
    Parameter(WithBound),
}

fn associated_function<'a, B>(body: impl Parser<'a, B>) -> impl Parser<'a, AssociatedFunction<B>> {
    let changing = optional(keyword("mut"));
    let borrowed = (symbol("&"), optional(lifetime), changing, keyword("self"));
    let borrowed = sequence(borrowed, |(_, _, changing, _)| {
        First::Receiver(changing.map_or(Receiver::Reference, |()| Receiver::Changing))
    });
    let owned = map(keyword("self"), |()| First::Receiver(Receiver::Value));
    let named = sequence((name, symbol(":"), parameter_type), |(name, _, ty)| {
        First::Parameter(ty.declared(name))
    });
    let owned = sequence(
        (optional(keyword("mut")), either((owned, named))),
        |(_, first)| first,
    );
    let more = sequence(
        (symbol(","), separated(parameter, symbol(","))),
        |(_, more)| more,
    );
    let parameters = sequence(
        (either((borrowed, owned)), optional(more)),
        |(first, more)| {
            let more = more.unwrap_or_default();
            match first {
                First::Receiver(receiver) => (Some(receiver), more),
                First::Parameter(first) => (None, std::iter::once(first).chain(more).collect()),
            }
        },
    );
    sequence((head(optional(parameters)), body), |(head, body)| {
        let Head {
            name,
            generics,
            parameters,
            result,
        } = head;
        let (receiver, parameters) = parameters.unwrap_or_default();
        AssociatedFunction {
            receiver,
            signature: Head {
                name,
                generics,
                parameters,
                result,
            }
            .into(),
            body,
        }
    })
}

fn ty(input: Input<'_>) -> Parsed<'_, Type> {
    either((
        reference,
        map(object, Type::Object),
        named_type(Type::Value),
    ))(input)
}

fn borrow(input: Input<'_>) -> Parsed<'_, ()> {
    sequence((lifetime, optional(symbol(","))), |(_, _)| ())(input)
}

fn type_arguments(input: Input<'_>) -> Parsed<'_, Vec<Type>> {
    let types = nested(separated(ty, symbol(",")));
    let parts = (symbol("<"), many(borrow), types, symbol(">"));
    sequence(parts, |(_, _, types, _)| types)(input)
}

fn named_type<'a, T>(build: impl Fn(NamedType) -> T) -> impl Parser<'a, T> {
    let parts = (
        either((name, own)),
        many(after_name),
        optional(type_arguments),
    );
    sequence(parts, move |(first, more, arguments)| {
        build(NamedType {
            name: (first, more).into(),
            arguments: arguments.unwrap_or_default(),
        })
    })
}

fn object(input: Input<'_>) -> Parsed<'_, Name> {
    let lifetime = sequence((symbol("+"), lifetime), |(_, _)| ());
    let parts = (
        keyword("dyn"),
        name,
        many(after_name),
        optional(lifetimes),
        many(lifetime),
    );
    sequence(parts, |(_, first, more, _, _)| (first, more).into())(input)
}

fn slice(input: Input<'_>) -> Parsed<'_, Type> {
    let parts = (line, symbol("["), nested(ty), symbol("]"));
    let slice = sequence(parts, |(line, _, element, _)| {
        let element = Box::new(element);
        Type::Slice { line, element }
    });
    slice(input)
}

fn reference(input: Input<'_>) -> Parsed<'_, Type> {
    let referred = either((
        slice,
        map(object, Type::ReferenceToObject),
        named_type(Type::Reference),
    ));
    let referred = expecting("a name", referred);
    let parts = (symbol("&"), optional(lifetime), referred);
    sequence(parts, |(_, _, referred)| referred)(input)
}

enum End {
    Statement,
    Block,
}

fn block(input: Input<'_>) -> Parsed<'_, Block> {
    let ty = sequence((symbol(":"), ty), |(_, ty)| ty);
    let init = sequence((symbol("="), expr), |(_, init)| init);
    let binding = sequence(
        (
            keyword("let"),
            optional(keyword("mut")),
            name,
            optional(ty),
            optional(init),
            symbol(";"),
        ),
        |(_, _, name, ty, init, _)| ControlFlow::Continue(Statement::Let(Let { name, ty, init })),
    );
    let end = either((
        map(symbol(";"), |()| End::Statement),
        map(symbol("}"), |()| End::Block),
    ));
    let end = expecting("}", end);
    let ended = |(expr, end)| match end {
        End::Statement => ControlFlow::Continue(Statement::Expression(expr)),
        End::Block => ControlFlow::Break(Some(Box::new(expr))),
    };
    let members = sequence((steps_after_block, ahead(&end)), |(steps, ())| steps);
    let steps = map(optional(members), Option::unwrap_or_default);
    let whole = sequence(
        (chain(whole, steps, member), optional(&end)),
        |(expr, end)| match end {
            None => ControlFlow::Continue(Statement::Unit(expr)),
            Some(end) => ended((expr, end)),
        },
    );
    let value = sequence((expr, &end), ended);
    let empty = map(symbol("}"), |()| ControlFlow::Break(None));
    let item = expecting("an expression", either((empty, binding, whole, value)));
    let items = nested(until_break(item));
    let block = sequence((symbol("{"), items), |(_, (statements, value))| Block {
        statements,
        value,
    });
    block(input)
}

fn whole(input: Input<'_>) -> Parsed<'_, Expr> {
    sequence((line, with_block), |(line, kind)| Expr { line, kind })(input)
}

fn with_block(input: Input<'_>) -> Parsed<'_, Kind> {
    either((condition, matching, looping, map(block, Kind::Block)))(input)
}

fn looping(input: Input<'_>) -> Parsed<'_, Kind> {
    let label = sequence((label, symbol(":")), |(label, ())| label);
    let condition = map(nested(expr_before_block), Box::new);
    let named = sequence((optional(keyword("mut")), name), |(_, name)| Some(name));
    let variable = expecting("a name", either((map(keyword("_"), |()| None), named)));
    let pair = (&variable, symbol(","), &variable, optional(symbol(",")));
    let pair = sequence(pair, |(first, _, second, _)| Variables::Pair(first, second));
    let variables = either((enclosed("(", pair, ")"), map(&variable, Variables::One)));
    let bound = map(
        nested(|input| operators(named_before_block, input)),
        Box::new,
    );
    let limit = either((
        map(symbol(".."), |()| Limit::Excluded),
        map(symbol("..="), |()| Limit::Included),
    ));
    let has_end = ahead(token("the end of the range", |next| {
        (next.text != "{").then_some(())
    }));
    let rest = sequence((limit, has_end, &bound), |(limit, (), end)| (limit, end));
    let over = sequence((&bound, optional(rest)), |(start, rest)| match rest {
        Some((limit, end)) => Over::Range { start, limit, end },
        None => Over::Items(start),
    });
    let form = either((
        map(keyword("loop"), |()| LoopForm::Endless),
        sequence((keyword("while"), condition), |(_, condition)| {
            LoopForm::While(condition)
        }),
        sequence(
            (keyword("for"), variables, keyword("in"), over),
            |(_, variables, _, over)| LoopForm::For { variables, over },
        ),
    ));
    let looping = sequence(
        (optional(label), expecting("a loop", form), block),
        |(label, form, body)| Kind::Loop { label, form, body },
    );
    looping(input)
}

fn matching(input: Input<'_>) -> Parsed<'_, Kind> {
    let arm = |input| {
        let steps = map(optional(steps_after_block), Option::unwrap_or_default);
        let value = either((chain(whole, steps, member), expr));
        let parts = (alternatives, symbol("=>"), value, optional(symbol(",")));
        let arm = sequence(parts, |(alternatives, _, value, _)| Arm {
            alternatives,
            value,
        });
        arm(input)
    };
    let arms = sequence((arm, many(arm)), |(first, more)| AtLeastOne { first, more });
    let subject = map(nested(expr_before_block), Box::new);
    let arms = map(enclosed("{", arms, "}"), Box::new);
    let matching = sequence((keyword("match"), subject, arms), |(_, subject, arms)| {
        Kind::Match { subject, arms }
    });
    matching(input)
}

fn alternatives(input: Input<'_>) -> Parsed<'_, AtLeastOne<Pattern>> {
    let another = sequence((symbol("|"), pattern), |(_, pattern)| pattern);
    let alternatives = sequence(
        (optional(symbol("|")), pattern, many(another)),
        |(_, first, more)| AtLeastOne { first, more },
    );
    expecting("a pattern", alternatives)(input)
}

enum AfterName {
    Variant(Name, FieldPatterns),
    Fields(Vec<Listed<AtLeastOne<Pattern>>>),
}

fn pattern(input: Input<'_>) -> Parsed<'_, Pattern> {
    let integer = sequence(
        (optional(symbol("-")), integer),
        |(minus, (magnitude, suffix))| PatternForm::Integer {
            sign: minus.map_or(Sign::Positive, |()| Sign::Negative),
            magnitude,
            suffix,
        },
    );
    let rest = || symbol("..");
    let position = either((
        map(rest(), |()| Listed::Rest),
        map(alternatives, Listed::Field),
    ));
    let tuple = enclosed("(", separated(position, symbol(",")), ")");
    let inside = sequence((symbol(":"), alternatives), |(_, inside)| inside);
    let field = sequence((name, optional(inside)), |(name, inside)| {
        let binding = || AtLeastOne {
            first: Pattern {
                line: name.line,
                form: PatternForm::Binding(name.text.clone()),
            },
            more: Vec::new(),
        };
        let inside = inside.unwrap_or_else(binding);
        Listed::Field((name, inside))
    });
    let with_name = either((map(rest(), |()| Listed::Rest), field));
    let with_names = separated(with_name, symbol(","));
    let fields = either((
        map(&tuple, Fields::Tuple),
        map(enclosed("{", with_names, "}"), Fields::Named),
    ));
    let variant = sequence(
        (symbol("::"), name, optional(fields)),
        |(_, variant, fields)| AfterName::Variant(variant, fields.unwrap_or(Fields::Unit)),
    );
    let after = either((variant, map(&tuple, AfterName::Fields)));
    let named = sequence(
        (either((name, own)), optional(after)),
        |(name, after)| match after {
            Some(AfterName::Variant(variant, fields)) => PatternForm::Variant {
                path: Path {
                    definition: name.into(),
                    variant: variant.into(),
                },
                fields,
            },
            Some(AfterName::Fields(fields)) => PatternForm::Tuple {
                name: name.text,
                fields,
            },
            None => PatternForm::Binding(name.text),
        },
    );
    let form = either((
        map(keyword("_"), |()| PatternForm::Wildcard),
        map(keyword("true"), |()| PatternForm::Bool(true)),
        map(keyword("false"), |()| PatternForm::Bool(false)),
        integer,
        map(string, PatternForm::Text),
        named,
    ));
    let pattern = sequence((line, form), |(line, form)| Pattern { line, form });
    expecting("a pattern", pattern)(input)
}

fn condition(input: Input<'_>) -> Parsed<'_, Kind> {
    let chained = sequence((line, condition), |(line, kind)| Block {
        statements: Vec::new(),
        value: Some(Box::new(Expr { line, kind })),
    });
    let otherwise = nested(either((chained, block)));
    let otherwise = sequence((keyword("else"), otherwise), |(_, otherwise)| otherwise);
    let nothing = || Block {
        statements: Vec::new(),
        value: None,
    };
    let condition = sequence(
        (
            keyword("if"),
            nested(expr_before_block),
            block,
            optional(otherwise),
        ),
        |(_, condition, then, otherwise)| Kind::If {
            condition: Box::new(condition),
            then,
            otherwise: otherwise.unwrap_or_else(nothing),
        },
    );
    condition(input)
}

fn expr(input: Input<'_>) -> Parsed<'_, Expr> {
    assignment(named, input)
}

fn expr_before_block(input: Input<'_>) -> Parsed<'_, Expr> {
    assignment(named_before_block, input)
}

type Rule<T> = for<'a> fn(Input<'a>) -> Parsed<'a, T>;

fn named(input: Input<'_>) -> Parsed<'_, Kind> {
    let values = either((map(values, Fields::Named), map(arguments, Fields::Tuple)));
    with_name(values)(input)
}

fn named_before_block(input: Input<'_>) -> Parsed<'_, Kind> {
    with_name(map(arguments, Fields::Tuple))(input)
}

enum AfterPath {
    Fields(Fields<Expr, (Name, Expr)>),
    Elements(Elements),
}

fn elements(input: Input<'_>) -> Parsed<'_, Elements> {
    let count = sequence((symbol(";"), expr), |(_, count)| AfterFirst::Count(count));
    let more = sequence((symbol(","), separated(expr, symbol(","))), |(_, more)| {
        AfterFirst::More(more)
    });
    let after_first = optional(either((count, more)));
    let first = sequence((expr, after_first), |(first, after)| match after {
        None => Elements::Listed(vec![first]),
        Some(AfterFirst::More(more)) => {
            Elements::Listed(std::iter::once(first).chain(more).collect())
        }
        Some(AfterFirst::Count(count)) => Elements::Repeated {
            value: Box::new(first),
            count: Box::new(count),
        },
    });
    let nothing = || Elements::Listed(Vec::new());
    map(optional(first), move |first| first.unwrap_or_else(nothing))(input)
}

enum AfterFirst {
    Count(Expr),
    More(Vec<Expr>),
}

fn with_name<'a>(values: impl Parser<'a, Fields<Expr, (Name, Expr)>>) -> impl Parser<'a, Kind> {
    let elements = either((enclosed("[", elements, "]"), enclosed("(", elements, ")")));
    let elements = sequence((symbol("!"), elements), |(_, elements)| {
        AfterPath::Elements(elements)
    });
    let after = either((elements, map(values, AfterPath::Fields)));
    let arguments = map(type_arguments, Segment::Arguments);
    let segment = either((arguments, map(name, Segment::Name)));
    let segment = sequence((symbol("::"), segment), |(_, segment)| segment);
    let parts = (either((name, own)), many(segment), optional(after));
    sequence(parts, |(first, more, after)| {
        let start = (Vec::new(), NamedType::from(first));
        let (before, last) =
            more.into_iter()
                .fold(start, |(mut before, last), segment| match segment {
                    Segment::Arguments(arguments) => (before, NamedType { arguments, ..last }),
                    Segment::Name(name) => {
                        before.push(last);
                        (before, name.into())
                    }
                });
        let before = before.into_iter().reduce(NamedType::followed_by);
        let fields = match after {
            Some(AfterPath::Fields(fields)) => fields,
            None => Fields::Unit,
            Some(AfterPath::Elements(elements)) => {
                let named = match before {
                    Some(before) => before.followed_by(last),
                    None => last,
                };
                let name = named.name.text;
                return Kind::Macro { name, elements };
            }
        };
        if let Some(definition) = before {
            let path = Path {
                definition,
                variant: last,
            };
            return Kind::Variant { path, fields };
        }
        match fields {
            Fields::Unit if last.arguments.is_empty() => Kind::Local(last.name.text),
            Fields::Unit => Kind::Instance(last),
            Fields::Tuple(arguments) => Kind::Call {
                function: last,
                arguments,
            },
            Fields::Named(fields) => Kind::Struct { name: last, fields },
        }
    })
}

enum Segment {
    Name(Name),
    Arguments(Vec<Type>),
}

impl NamedType {
    fn followed_by(self, next: Self) -> Self {
        NamedType {
            name: (self.name, vec![next.name]).into(),
            arguments: self.arguments.into_iter().chain(next.arguments).collect(),
        }
    }
}

impl From<Name> for NamedType {
    fn from(name: Name) -> Self {
        let arguments = Vec::new();
        NamedType { name, arguments }
    }
}

fn assignment(named: Rule<Kind>, input: Input<'_>) -> Parsed<'_, Expr> {
    let assigning = either((
        map(symbol("="), |()| None),
        map(symbol("+="), |()| Some(Arithmetic::Add)),
        map(symbol("-="), |()| Some(Arithmetic::Subtract)),
        map(symbol("*="), |()| Some(Arithmetic::Multiply)),
        map(symbol("/="), |()| {
            Some(Arithmetic::Divide(Division::Quotient))
        }),
        map(symbol("%="), |()| {
            Some(Arithmetic::Divide(Division::Remainder))
        }),
    ));
    let value = nested(|input| assignment(named, input));
    let assigned = chain(
        |input| operators(named, input),
        optional(sequence((assigning, value), identity)),
        |place, (operator, value)| {
            let line = place.line;
            let [place, value] = [place, value].map(Box::new);
            let kind = match operator {
                None => Kind::Assign { place, value },
                Some(operator) => Kind::Calculate {
                    place,
                    operator,
                    value,
                },
            };
            Expr { line, kind }
        },
    );
    assigned(input)
}

fn operators(named: Rule<Kind>, input: Input<'_>) -> Parsed<'_, Expr> {
    let unary = |input| unary(named, input);
    let and = map(symbol("&&"), |()| Operator::Logical(Logical::And));
    let or = map(symbol("||"), |()| Operator::Logical(Logical::Or));
    let equality = |equality| move |()| Operator::Equality(equality);
    let ordering = |ordering| move |()| Operator::Ordering(ordering);
    let greater = sequence((symbol(">"), optional(symbol("="))), |(_, equal)| {
        let ordering = equal.map_or(Ordering::Greater, |()| Ordering::GreaterEqual);
        Operator::Ordering(ordering)
    });
    let comparing = either((
        map(symbol("=="), equality(Equality::Equal)),
        map(symbol("!="), equality(Equality::NotEqual)),
        map(symbol("<"), ordering(Ordering::Less)),
        map(symbol("<="), ordering(Ordering::LessEqual)),
        greater,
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
    let value = || {
        let value = optional(nested(|input| assignment(named, input)));
        map(value, |value| value.map(Box::new))
    };
    let left = either((
        sequence((keyword("return"), value()), |(_, value)| {
            Kind::Return(value)
        }),
        sequence(
            (keyword("break"), optional(label), value()),
            |(_, label, value)| Kind::Break { label, value },
        ),
        sequence((keyword("continue"), optional(label)), |(_, label)| {
            Kind::Continue { label }
        }),
    ));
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
        left,
    ));
    let kind = either((
        map(keyword("true"), |()| Kind::Bool(true)),
        map(keyword("false"), |()| Kind::Bool(false)),
        map(integer, |(magnitude, suffix)| Kind::Integer {
            magnitude,
            suffix,
        }),
        map(string, Kind::Text),
        with_block,
        named,
    ));
    let prefixed = sequence((line, prefixed), |(line, kind)| Expr { line, kind });
    let located = sequence((line, kind), |(line, kind)| Expr { line, kind });
    let value = with_members(either((enclosed("(", expr, ")"), located)));
    expecting("an expression", either((prefixed, value)))(input)
}

enum Step {
    Method(NamedType, Vec<Expr>),
    Field(Name),
    Try(usize),
    Index(Expr),
}

fn step(input: Input<'_>) -> Parsed<'_, Step> {
    let types = sequence((symbol("::"), type_arguments), |(_, types)| types);
    let called = sequence((optional(types), arguments), |(types, arguments)| {
        (types.unwrap_or_default(), arguments)
    });
    let member = sequence(
        (symbol("."), name, optional(called)),
        |(_, name, called)| match called {
            Some((types, values)) => {
                let arguments = types;
                Step::Method(NamedType { name, arguments }, values)
            }
            None => Step::Field(name),
        },
    );
    let question = sequence((line, symbol("?")), |(line, ())| Step::Try(line));
    either((question, member))(input)
}

fn index(input: Input<'_>) -> Parsed<'_, Step> {
    map(enclosed("[", expr, "]"), Step::Index)(input)
}

fn steps_after_block(input: Input<'_>) -> Parsed<'_, Vec<Step>> {
    let steps = sequence((step, many(either((step, index)))), |(first, more)| {
        std::iter::once(first).chain(more).collect()
    });
    steps(input)
}

fn with_members<'a>(receiver: impl Parser<'a, Expr>) -> impl Parser<'a, Expr> {
    chain(receiver, many(either((step, index))), member)
}

fn member(receiver: Expr, step: Step) -> Expr {
    let line = receiver.line;
    let receiver = Box::new(receiver);
    let kind = match step {
        Step::Method(method, arguments) => Kind::Method {
            receiver,
            method,
            arguments,
        },
        Step::Field(field) => Kind::Field { receiver, field },
        Step::Try(line) => Kind::Try {
            operand: receiver,
            line,
        },
        Step::Index(index) => {
            let index = Box::new(index);
            Kind::Index { receiver, index }
        }
    };
    Expr { line, kind }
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
