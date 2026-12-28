use std::convert::identity;
use std::ops::ControlFlow;

use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::parse::combinator::{
    Input, Parsed, Parser, ahead, chain, checked, continued, dependent, either, expecting,
    extended, followed, many, map, nested, optional, separated, sequence, token, unless_break,
    until_break,
};
use crate::parse::format::format;
use crate::parse::token::{
    BRACKETS, byte, character, closing, enclosed, end, float, inner_attribute, integer, keyword,
    keyword_among, label, lifetime, line, name, other_than, outer, own, position, string, symbol,
    word,
};
use crate::primitive::{
    Arithmetic, Bitwise, Direction, Division, Ending, Equality, Extent, Limit, Logical, Operator,
    Ordering, Range, Sign, Stream,
};
use crate::syntax::{
    Argument, Arm, AssociatedFunction, Block, Bound, BoundArgument, BoundArguments, Bounded,
    Capture, Capturing, Closure, ClosureParameter, Condition, Constant, Content, Definition,
    Elements, Expr, Field, FieldPatterns, Fields, File, Float, Function, FunctionType, Generics,
    Implementation, Imported, Init, Kind, Let, Listed, Literal, LoopForm, Macro, Matched, Message,
    Module, ModuleBody, Name, NamedType, Number, Object, Parameter, ParameterType, Path, PathOwner,
    Pattern, PatternForm, Piece, QualifiedName, RangeEnd, Receiver, Segment, Signature, Statement,
    Trait, Type, Use, Variant, VariantForm, Visibility, Visible,
};

enum Item {
    Module(Module),
    Use(Vec<Use>),
    Constant(Constant),
    Definition(Definition),
    Trait(Trait),
    Implementation(Implementation),
    Function(Function),
}

impl Item {
    fn marked(self, marks: &[Mark]) -> Result<Self, Error> {
        match (self, marks) {
            (Item::Definition(definition), marks) => {
                let marks = marks.iter();
                let definition = marks.fold(definition, |mut definition, mark| {
                    match &mark.meaning {
                        OfDefinition::Derives(traits) => definition.derives.push(traits.clone()),
                        OfDefinition::Representation(hints) => {
                            definition.representation.extend_from_slice(hints);
                        }
                    }
                    definition
                });
                Ok(Item::Definition(definition))
            }
            (item, []) => Ok(item),
            (_, [mark, ..]) => Err(unsupported(&mark.name)),
        }
    }
}

const AN_ITEM: &str =
    "a function, a constant, a struct, an enum, a trait, an impl block or a module";

pub(crate) fn file(input: Input<'_>) -> Parsed<'_, File> {
    sequence((items, expecting(AN_ITEM, end)), |(file, _)| file)(input)
}

fn items(input: Input<'_>) -> Parsed<'_, File> {
    let used = map(uses, Item::Use);
    let end = expecting(AN_ITEM, symbol("}"));
    let here = (symbol("{"), nested(items), end);
    let here = sequence(here, |(_, file, _)| ModuleBody::Here(file));
    let elsewhere = map(symbol(";"), |()| ModuleBody::Elsewhere);
    let module = (keyword("mod"), name, either((here, elsewhere)));
    let module = sequence(module, |(_, name, body)| {
        Item::Module(Module { name, body })
    });
    let kind = either((
        either((
            module,
            used,
            map(fixed, Item::Constant),
            constant_or(function, Item::Function, Item::Constant),
        )),
        map(definition, Item::Definition),
        map(definition_of_trait, Item::Trait),
        map(implementation, Item::Implementation),
        map(function, Item::Function),
    ));
    let kind = expecting(AN_ITEM, kind);
    let kept = sequence((optional(visibility), kind), identity);
    let item = dependent(attributes, move |presence, input| match presence {
        Presence::LeftOut => map(left_out_item, |()| None)(input),
        Presence::Kept(marks) => {
            let marked = map(&kept, |(visibility, item)| {
                Ok(Some((visibility, item.marked(marks)?)))
            });
            checked(marked)(input)
        }
    });
    let item = map(item, |(_, item)| item);
    let items = sequence((inner_attributes, many(item)), |(_, items)| items);
    map(items, |items| {
        items
            .into_iter()
            .flatten()
            .fold(File::default(), |mut file, (visibility, item)| {
                let visibility = visibility.unwrap_or(Visibility::Module);
                let items = &mut file.items;
                match item {
                    Item::Module(item) => file.modules.push(Visible { visibility, item }),
                    Item::Use(uses) => {
                        let uses = uses.into_iter();
                        items
                            .uses
                            .extend(uses.map(|item| Visible { visibility, item }));
                    }
                    Item::Constant(item) => items.constants.push(Visible { visibility, item }),
                    Item::Definition(item) => {
                        items.definitions.push(Visible { visibility, item });
                    }
                    Item::Trait(item) => items.traits.push(Visible { visibility, item }),
                    Item::Implementation(item) => items.implementations.push(item),
                    Item::Function(item) => items.functions.push(Visible { visibility, item }),
                }
                file
            })
    })(input)
}

fn constant(input: Input<'_>) -> Parsed<'_, Constant> {
    let parts = (
        name,
        sequence((symbol(":"), ty), |(_, ty)| ty),
        sequence((symbol("="), expr), |(_, value)| value),
        symbol(";"),
    );
    sequence(parts, |(name, ty, value, _)| Constant { name, ty, value })(input)
}

fn constant_or<'a, F, T>(
    function: impl Parser<'a, F>,
    of_function: impl Fn(F) -> T,
    of_constant: impl Fn(Constant) -> T,
) -> impl Parser<'a, T> {
    let item = either((map(function, of_function), map(constant, of_constant)));
    sequence((keyword("const"), item), |(_, item)| item)
}

fn fixed(input: Input<'_>) -> Parsed<'_, Constant> {
    let changing = sequence((keyword("mut"), name), |(_, Name { line, text: name })| {
        let construct = "static that can change";
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    });
    let item = either((changing, map(constant, Ok)));
    let fixed = sequence((keyword("static"), item), |(_, item)| item);
    checked(fixed)(input)
}

enum Beyond {
    Used(Use),
    Everything(usize),
}

enum AfterUsed {
    Beyond(Vec<Beyond>),
    As(Imported),
}

fn uses(input: Input<'_>) -> Parsed<'_, Vec<Use>> {
    let uses = (keyword("use"), used, symbol(";"));
    sequence(uses, |(_, uses, _)| uses)(input)
}

fn used(input: Input<'_>) -> Parsed<'_, Vec<Use>> {
    let everything = |input| {
        let everything = sequence((line, symbol("*")), |(line, _)| {
            vec![Beyond::Everything(line)]
        });
        everything(input)
    };
    let inner_uses = |input| nested(used)(input);
    let inner = map(inner_uses, |uses| {
        uses.into_iter().map(Beyond::Used).collect::<Vec<_>>()
    });
    let listed = separated(either((everything, &inner)), symbol(","));
    let listed = map(enclosed("{", listed, "}"), |listed| {
        listed.into_iter().flatten().collect()
    });
    let beyond = either((everything, listed, &inner));
    let beyond = sequence((symbol("::"), beyond), |(_, beyond)| {
        AfterUsed::Beyond(beyond)
    });
    let other = either((
        map(name, |name| Imported::Named(name.text)),
        map(keyword("_"), |()| Imported::Nothing),
    ));
    let other = sequence((keyword("as"), other), |(_, other)| AfterUsed::As(other));
    let several = separated(inner_uses, symbol(","));
    let several = map(enclosed("{", several, "}"), |uses| {
        uses.into_iter().flatten().collect()
    });
    let parts = (start_of_path, optional(either((beyond, other))));
    let used = sequence(parts, |(first, after)| {
        let imported = match after {
            Some(AfterUsed::Beyond(beyond)) => {
                let beyond = beyond.into_iter().map(|beyond| match beyond {
                    Beyond::Everything(line) => Use {
                        path: QualifiedName {
                            line,
                            qualifier: Vec::new(),
                            name: first.text.clone(),
                        },
                        imported: Imported::Everything,
                    },
                    Beyond::Used(Use { mut path, imported }) => {
                        let itself = Imported::Named("self".to_string());
                        let imported = match path.segments()[..] {
                            ["self"] if imported == itself => Imported::Named(first.text.clone()),
                            _ => imported,
                        };
                        path.qualifier.insert(0, first.text.clone());
                        Use { path, imported }
                    }
                });
                return beyond.collect();
            }
            Some(AfterUsed::As(imported)) => imported,
            None => Imported::Named(first.text.clone()),
        };
        let path = QualifiedName::from((first, Vec::new()));
        vec![Use { path, imported }]
    });
    either((several, used))(input)
}

fn after_name(input: Input<'_>) -> Parsed<'_, Name> {
    let name = either((name, outer));
    sequence((symbol("::"), name), |(_, name)| name)(input)
}

fn root(input: Input<'_>) -> Parsed<'_, Name> {
    sequence((line, ahead(symbol("::"))), |(line, ())| {
        let text = String::new();
        Name { line, text }
    })(input)
}

fn start_of_path(input: Input<'_>) -> Parsed<'_, Name> {
    either((root, name, own))(input)
}

fn qualified_name(input: Input<'_>) -> Parsed<'_, QualifiedName> {
    let parts = (start_of_path, many(after_name));
    sequence(parts, QualifiedName::from)(input)
}

impl From<(Name, Vec<Name>)> for QualifiedName {
    fn from((first, more): (Name, Vec<Name>)) -> Self {
        let more = more.into_iter().map(|name| name.text);
        let start = (Vec::new(), first.text);
        let (qualifier, name) = more.fold(start, |(mut qualifier, last), name| {
            qualifier.push(last);
            (qualifier, name)
        });
        QualifiedName {
            line: first.line,
            qualifier,
            name,
        }
    }
}

const WITHOUT_EFFECT: [&str; 16] = [
    "allow",
    "automatically_derived",
    "cold",
    "deny",
    "deprecated",
    "doc",
    "expect",
    "forbid",
    "ignore",
    "inline",
    "must_use",
    "non_exhaustive",
    "recursion_limit",
    "should_panic",
    "type_length_limit",
    "warn",
];

const TOOLS: [&str; 5] = ["clippy", "diagnostic", "miri", "rust_analyzer", "rustfmt"];

struct Attribute {
    name: QualifiedName,
    meaning: Meaning,
}

enum Meaning {
    WithoutEffect,
    InTests,
    OfDefinition(OfDefinition),
    Unsupported,
}

enum OfDefinition {
    Derives(Vec<QualifiedName>),
    Representation(Vec<Name>),
}

struct Mark {
    name: QualifiedName,
    meaning: OfDefinition,
}

fn unsupported(attribute: &QualifiedName) -> Error {
    let construct = "attribute";
    let name = attribute.to_string();
    let reason = Reason::Meaning { construct, name };
    let line = attribute.line;
    Error { line, reason }
}

fn attribute(input: Input<'_>) -> Parsed<'_, Attribute> {
    let attribute = dependent(qualified_name, |of, input| match of.segments()[..] {
        ["derive"] => {
            let traits = enclosed("(", separated(qualified_name, symbol(",")), ")");
            let derives = map(traits, OfDefinition::Derives);
            map(derives, Meaning::OfDefinition)(input)
        }
        ["repr"] => {
            let detail = optional(enclosed("(", unread, ")"));
            let hint = sequence((name, detail), |(hint, _)| hint);
            let hints = enclosed("(", separated(hint, symbol(",")), ")");
            let representation = map(hints, OfDefinition::Representation);
            map(representation, Meaning::OfDefinition)(input)
        }
        ["cfg"] => {
            let tests = map(word("test"), |()| Meaning::InTests);
            let others = (word("not"), enclosed("(", word("test"), ")"));
            let others = sequence(others, |_| Meaning::WithoutEffect);
            let condition = expecting("test or not(test)", either((tests, others)));
            enclosed("(", condition, ")")(input)
        }
        ["test"] => Ok((Meaning::InTests, input)),
        [name] if WITHOUT_EFFECT.contains(&name) => map(unread, |()| Meaning::WithoutEffect)(input),
        [tool, _, ..] if TOOLS.contains(&tool) => map(unread, |()| Meaning::WithoutEffect)(input),
        _ => map(unread, |()| Meaning::Unsupported)(input),
    });
    let attribute = map(attribute, |(name, meaning)| Attribute { name, meaning });
    enclosed("[", attribute, "]")(input)
}

fn inner_attributes(input: Input<'_>) -> Parsed<'_, ()> {
    let inner = (inner_attribute, attribute);
    let inner = sequence(inner, |(_, Attribute { name, meaning })| match meaning {
        Meaning::WithoutEffect => Ok(()),
        Meaning::InTests | Meaning::OfDefinition(_) | Meaning::Unsupported => {
            Err(unsupported(&name))
        }
    });
    map(many(checked(inner)), |_| ())(input)
}

enum Presence<Marks> {
    Kept(Marks),
    LeftOut,
}

fn attributes(input: Input<'_>) -> Parsed<'_, Presence<Vec<Mark>>> {
    let outer = sequence((symbol("#"), attribute), |(_, attribute)| attribute);
    let marks = map(many(outer), |attributes| {
        let mut meanings = attributes.iter().map(|attribute| &attribute.meaning);
        if meanings.any(|meaning| matches!(meaning, Meaning::InTests)) {
            return Ok(Presence::LeftOut);
        }
        let marks = attributes.into_iter().filter_map(|attribute| {
            let Attribute { name, meaning } = attribute;
            match meaning {
                Meaning::WithoutEffect | Meaning::InTests => None,
                Meaning::OfDefinition(meaning) => Some(Ok(Mark { name, meaning })),
                Meaning::Unsupported => Some(Err(unsupported(&name))),
            }
        });
        marks.collect::<Result<_, _>>().map(Presence::Kept)
    });
    checked(marks)(input)
}

fn presence(input: Input<'_>) -> Parsed<'_, Presence<()>> {
    let presence = map(attributes, |presence| match presence {
        Presence::LeftOut => Ok(Presence::LeftOut),
        Presence::Kept(marks) => match marks.first() {
            None => Ok(Presence::Kept(())),
            Some(mark) => Err(unsupported(&mark.name)),
        },
    });
    checked(presence)(input)
}

fn attributed<'a, T>(part: impl Parser<'a, T>) -> impl Parser<'a, Option<T>> {
    sequence((presence, part), |(presence, part)| match presence {
        Presence::Kept(()) => Some(part),
        Presence::LeftOut => None,
    })
}

fn listed_with_attributes<'a, T>(part: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    let parts = separated(attributed(part), symbol(","));
    map(parts, |parts| parts.into_iter().flatten().collect())
}

fn left_out_item(input: Input<'_>) -> Parsed<'_, ()> {
    let word = || other_than(&["(", ")", "[", "]", "{", "}", ";"]);
    let round = || enclosed("(", unread, ")");
    let square = || enclosed("[", unread, "]");
    let curly = || enclosed("{", unread, "}");
    let head = || many(either((word(), round(), square())));
    let with_body = || sequence((head(), either((symbol(";"), curly()))), |_| ());
    let value = || {
        let value = many(either((word(), round(), square(), curly())));
        sequence((value, symbol(";")), |_| ())
    };
    let constant = either((
        sequence((either((map(name, |_| ()), keyword("_"))), value()), |_| ()),
        with_body(),
    ));
    let public = sequence((keyword("pub"), optional(round())), |_| ());
    let item = either((
        sequence((keyword_among(&["static", "type", "use"]), value()), |_| ()),
        sequence((keyword("const"), constant), |_| ()),
        with_body(),
    ));
    sequence((optional(public), item), |_| ())(input)
}

fn unread(input: Input<'_>) -> Parsed<'_, ()> {
    let unread = either((
        other_than(&BRACKETS),
        enclosed("(", unread, ")"),
        enclosed("[", unread, "]"),
        enclosed("{", unread, "}"),
    ));
    map(many(unread), |_| ())(input)
}

fn scope(input: Input<'_>) -> Parsed<'_, Visibility> {
    either((
        map(keyword("crate"), |()| Visibility::Crate),
        map(keyword("super"), |()| Visibility::Parent),
        map(keyword("self"), |()| Visibility::Module),
    ))(input)
}

fn visibility(input: Input<'_>) -> Parsed<'_, Visibility> {
    let scope = expecting("crate, super or self", scope);
    let visibility = sequence(
        (keyword("pub"), optional(enclosed("(", scope, ")"))),
        |(_, scope)| scope.unwrap_or(Visibility::Crate),
    );
    visibility(input)
}

fn definition(input: Input<'_>) -> Parsed<'_, Definition> {
    let build = |name, declared, conditions, content| Definition {
        derives: Vec::new(),
        representation: Vec::new(),
        name,
        generics: Generics::new(declared, conditions),
        content,
    };
    let tuple = (tuple_fields, optional(conditions), symbol(";"));
    let tuple = sequence(tuple, |(fields, conditions, ())| {
        (conditions, Fields::Tuple(fields))
    });
    let unit = map(symbol(";"), |()| Fields::Unit);
    let other = either((map(named_fields, Fields::Named), unit));
    let other = (optional(conditions), expecting("fields or ;", other));
    let fields = either((tuple, sequence(other, identity)));
    let variants = enclosed("{", listed_with_attributes(variant), "}");
    let variants = map(variants, Content::Enum);
    let definition = either((
        sequence(
            (keyword("struct"), name, optional(type_parameters), fields),
            |(_, name, declared, (conditions, fields))| {
                build(name, declared, conditions, Content::Struct(fields))
            },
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

fn listed_bounds(input: Input<'_>) -> Parsed<'_, Vec<Bound>> {
    let parameters = enclosed("(", separated(ty, symbol(",")), ")");
    let signature = (parameters, optional(result));
    let signature = sequence(signature, |(parameters, result)| {
        BoundArguments::Function(FunctionType { parameters, result })
    });
    let listed = map(after_lifetimes(argument), BoundArguments::Listed);
    let arguments = either((listed, signature));
    let bound = sequence(
        (
            optional(every_lifetime),
            qualified_name,
            optional(arguments),
        ),
        |(_, name, arguments)| {
            let arguments = arguments.unwrap_or_else(|| BoundArguments::Listed(Vec::new()));
            Some(Bound { name, arguments })
        },
    );
    let bound = either((map(lifetime, |()| None), bound));
    map(separated(bound, symbol("+")), |bounds| {
        bounds.into_iter().flatten().collect()
    })(input)
}

fn bounds(input: Input<'_>) -> Parsed<'_, Vec<Bound>> {
    sequence((symbol(":"), listed_bounds), |(_, bounds)| bounds)(input)
}

enum ArgumentRest {
    Assigned(Type),
    Path(Vec<Name>, Vec<Type>),
}

fn argument(input: Input<'_>) -> Parsed<'_, BoundArgument> {
    let assigned = sequence((symbol("="), ty), |(_, ty)| ArgumentRest::Assigned(ty));
    let path = sequence(
        (many(after_name), optional(type_arguments)),
        |(more, arguments)| ArgumentRest::Path(more, arguments.unwrap_or_default()),
    );
    let named = (start_of_path, either((assigned, path)));
    let named = sequence(named, |(first, after)| match after {
        ArgumentRest::Assigned(ty) => BoundArgument::Assigned(first, ty),
        ArgumentRest::Path(more, arguments) => {
            let name = (first, more).into();
            BoundArgument::Type(Type::Value(Box::new(NamedType { name, arguments })))
        }
    });
    either((
        named,
        map(reference, BoundArgument::Type),
        map(object, |object| BoundArgument::Type(Type::Object(object))),
    ))(input)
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
    let parameters = nested(listed_with_attributes(bounded));
    sequence((symbol("<"), parameters, closing), |(_, parameters, _)| {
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
    let condition = (optional(every_lifetime), bounded);
    let condition = sequence(condition, |(_, bounded)| bounded);
    let conditions = (keyword("where"), separated(condition, symbol(",")));
    let conditions = sequence(conditions, |(_, conditions)| {
        conditions.into_iter().flatten().collect()
    });
    conditions(input)
}

fn variant(input: Input<'_>) -> Parsed<'_, Variant> {
    let tuple = map(tuple_fields, |fields| {
        VariantForm::Fields(Fields::Tuple(fields))
    });
    let named = map(named_fields, |fields| {
        VariantForm::Fields(Fields::Named(fields))
    });
    let discriminant = sequence((symbol("="), expr), |(_, value)| {
        VariantForm::Discriminant(value)
    });
    let form = optional(either((tuple, named, discriminant)));
    let variant = sequence((name, form), |(name, form)| {
        let form = form.unwrap_or(VariantForm::Fields(Fields::Unit));
        Variant { name, form }
    });
    variant(input)
}

fn tuple_fields(input: Input<'_>) -> Parsed<'_, Vec<Type>> {
    let scoped = sequence((scope, symbol(")"), ty), |(_, _, ty)| {
        Parenthesized::Grouped(ty)
    });
    let tuple = sequence((nested(in_parentheses(ty)), symbol(")")), |(parts, _)| {
        parts
    });
    let after_parenthesis = sequence(
        (line, symbol("("), either((scoped, tuple))),
        |(line, _, parts)| grouped(line, parts),
    );
    let public = (keyword("pub"), either((after_parenthesis, ty)));
    let public = sequence(public, |(_, ty)| ty);
    let field = either((public, ty));
    enclosed("(", listed_with_attributes(field), ")")(input)
}

fn named_fields(input: Input<'_>) -> Parsed<'_, Vec<Field>> {
    let field = sequence(
        (optional(visibility), name, symbol(":"), ty),
        |(_, name, _, ty)| Field { name, ty },
    );
    enclosed("{", listed_with_attributes(field), "}")(input)
}

struct Head<P> {
    name: Name,
    generics: Generics,
    parameters: P,
    result: Option<Type>,
}

impl From<Head<Vec<Parameter>>> for Signature {
    fn from(head: Head<Vec<Parameter>>) -> Self {
        Signature {
            name: head.name,
            generics: head.generics,
            parameters: head.parameters,
            result: head.result,
        }
    }
}

fn result(input: Input<'_>) -> Parsed<'_, Type> {
    sequence((symbol("->"), ty), |(_, result)| result)(input)
}

fn head<'a, P>(parameters: impl Parser<'a, P>) -> impl Parser<'a, Head<P>> {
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

fn implementor(input: Input<'_>) -> Parsed<'_, Vec<Bound>> {
    sequence((keyword("impl"), listed_bounds), |(_, bounds)| bounds)(input)
}

fn parameter_type(input: Input<'_>) -> Parsed<'_, ParameterType> {
    let to = either((
        map(implementor, ParameterType::ReferenceToImplementor),
        map(behind_reference, ParameterType::Type),
    ));
    let parts = (symbol("&"), optional(lifetime), to);
    either((
        sequence(parts, |(_, _, to)| to),
        map(implementor, ParameterType::Implementor),
        map(ty, ParameterType::Type),
    ))(input)
}

fn parameter(input: Input<'_>) -> Parsed<'_, Parameter> {
    let parts = (pattern, symbol(":"), parameter_type);
    sequence(parts, |(pattern, _, ty)| Parameter { pattern, ty })(input)
}

fn function(input: Input<'_>) -> Parsed<'_, Function> {
    let parameters = listed_with_attributes(parameter);
    let function = sequence((head(parameters), block), |(head, body)| Function {
        signature: head.into(),
        body,
    });
    function(input)
}

fn definition_of_trait(input: Input<'_>) -> Parsed<'_, Trait> {
    let body = either((map(symbol(";"), |()| None), map(block, Some)));
    let functions = members("a function", associated_function(body));
    let parts = (
        keyword("trait"),
        name,
        optional(type_parameters),
        optional(bounds),
        optional(conditions),
        functions,
    );
    let definition = sequence(
        parts,
        |(_, name, declared, supertraits, conditions, functions)| Trait {
            name,
            generics: Generics::new(declared, conditions),
            supertraits: supertraits.unwrap_or_default(),
            functions,
        },
    );
    definition(input)
}

enum Member {
    Constant(Constant),
    Function(AssociatedFunction),
}

fn implementation(input: Input<'_>) -> Parsed<'_, Implementation> {
    let assigned = (keyword("type"), name, symbol("="), ty, symbol(";"));
    let function = associated_function(block);
    let member = either((
        constant_or(&function, Member::Function, Member::Constant),
        map(&function, Member::Function),
    ));
    let member = either((
        sequence(assigned, |_| None),
        map(sequence((optional(visibility), member), identity), Some),
    ));
    let target = sequence((keyword("for"), named_type(identity)), |(_, of)| of);
    let implementation = sequence(
        (
            keyword("impl"),
            optional(type_parameters),
            named_type(identity),
            optional(target),
            optional(conditions),
            members("a function or a constant", member),
        ),
        |(_, declared, first, target, conditions, members)| {
            let (of, implemented) = match target {
                None => (first, None),
                Some(of) => (of, Some(first)),
            };
            let implementation = Implementation {
                generics: Generics::new(declared, conditions),
                of,
                implemented,
                constants: Vec::new(),
                functions: Vec::new(),
            };
            let members = members.into_iter().flatten();
            members.fold(
                implementation,
                |mut implementation, (visibility, member)| {
                    let visibility = visibility.unwrap_or(Visibility::Module);
                    match member {
                        Member::Constant(constant) => implementation.constants.push(constant),
                        Member::Function(item) => {
                            implementation.functions.push(Visible { visibility, item });
                        }
                    }
                    implementation
                },
            )
        },
    );
    implementation(input)
}

fn members<'a, T>(expected: &'static str, member: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    let end = expecting(expected, symbol("}"));
    let member = dependent(presence, move |presence, input| match presence {
        Presence::Kept(()) => map(&member, Some)(input),
        Presence::LeftOut => map(left_out_item, |()| None)(input),
    });
    let members = sequence((inner_attributes, many(member)), |(_, members)| {
        let members = members.into_iter();
        members.filter_map(|(_, member)| member).collect()
    });
    sequence((symbol("{"), nested(members), end), |(_, members, _)| {
        members
    })
}

enum First {
    Receiver(Receiver),
    Parameter(Box<PatternForm>, ParameterType),
}

fn associated_function<'a, B>(body: impl Parser<'a, B>) -> impl Parser<'a, AssociatedFunction<B>> {
    let itself = |receiver: Receiver| map(keyword("self"), move |()| First::Receiver(receiver));
    let typed = || sequence((symbol(":"), parameter_type), |(_, ty)| ty);
    let behind_mutable = sequence((inside_of_reference, typed()), |(inside, ty)| {
        First::Parameter(Box::new(PatternForm::MutableReference(inside)), ty)
    });
    let with_lifetime = (lifetime, optional(keyword("mut")), keyword("self"));
    let with_lifetime = sequence(with_lifetime, |(_, changing, _)| {
        First::Receiver(changing.map_or(Receiver::Reference, |()| Receiver::Changing))
    });
    let borrowed = either((
        with_lifetime,
        sequence(
            (
                keyword("mut"),
                either((itself(Receiver::Changing), behind_mutable)),
            ),
            |(_, first)| first,
        ),
        itself(Receiver::Reference),
        sequence((inside_of_reference, typed()), |(inside, ty)| {
            First::Parameter(Box::new(PatternForm::Reference(inside)), ty)
        }),
    ));
    let changing = (name, optional(inside_of_name), typed());
    let changing = sequence(changing, |(name, inside, ty)| {
        let form = PatternForm::captured(Capture::Value, name, inside);
        First::Parameter(Box::new(form), ty)
    });
    let changing = either((itself(Receiver::Value), changing));
    let other = sequence((pattern, typed()), |(Pattern { form, .. }, ty)| {
        First::Parameter(Box::new(form), ty)
    });
    let first = either((
        sequence((symbol("&"), borrowed), |(_, first)| first),
        sequence((keyword("mut"), changing), |(_, first)| first),
        itself(Receiver::Value),
        other,
    ));
    let more = sequence(
        (symbol(","), listed_with_attributes(parameter)),
        |(_, more)| more,
    );
    let first = attributed(sequence((line, first), identity));
    let parameters = sequence((first, optional(more)), |(first, more)| {
        let more = more.unwrap_or_default();
        match first {
            None => (None, more),
            Some((_, First::Receiver(receiver))) => (Some(receiver), more),
            Some((line, First::Parameter(form, ty))) => {
                let pattern = Pattern { line, form: *form };
                let first = Parameter { pattern, ty };
                (None, std::iter::once(first).chain(more).collect())
            }
        }
    });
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

enum Parenthesized<T> {
    Nothing,
    Grouped(T),
    Tuple(AtLeastOne<T>),
}

fn in_parentheses<'a, T>(part: impl Parser<'a, T> + Copy) -> impl Parser<'a, Parenthesized<T>> {
    let nothing = |()| Parenthesized::Nothing;
    let more = sequence((symbol(","), separated(part, symbol(","))), |(_, more)| {
        more
    });
    let parts = sequence((part, optional(more)), |(first, more)| match more {
        None => Parenthesized::Grouped(first),
        Some(more) => Parenthesized::Tuple(AtLeastOne { first, more }),
    });
    either((map(ahead(symbol(")")), nothing), parts))
}

fn parenthesized<'a, T>(part: impl Parser<'a, T> + Copy) -> impl Parser<'a, Parenthesized<T>> {
    enclosed("(", in_parentheses(part), ")")
}

fn grouped(line: usize, parts: Parenthesized<Type>) -> Type {
    match parts {
        Parenthesized::Nothing => Type::Unit { line },
        Parenthesized::Grouped(inside) => inside,
        Parenthesized::Tuple(parts) => {
            let parts = Box::new(parts);
            Type::Tuple { line, parts }
        }
    }
}

fn type_in_parentheses(input: Input<'_>) -> Parsed<'_, Type> {
    let parts = (line, parenthesized(ty));
    sequence(parts, |(line, parts)| grouped(line, parts))(input)
}

fn ty(input: Input<'_>) -> Parsed<'_, Type> {
    either((
        reference,
        map(object, Type::Object),
        type_in_parentheses,
        sequence((line, keyword("_")), |(line, ())| Type::Omitted { line }),
        named_type(|named| Type::Value(Box::new(named))),
    ))(input)
}

fn borrow(input: Input<'_>) -> Parsed<'_, ()> {
    sequence((lifetime, optional(symbol(","))), |(_, _)| ())(input)
}

fn every_lifetime(input: Input<'_>) -> Parsed<'_, ()> {
    let parts = (keyword("for"), symbol("<"), many(borrow), closing);
    sequence(parts, |_| ())(input)
}

fn after_lifetimes<'a, T>(argument: impl Parser<'a, T>) -> impl Parser<'a, Vec<T>> {
    let arguments = nested(separated(argument, symbol(",")));
    let parts = (symbol("<"), many(borrow), arguments, closing);
    sequence(parts, |(_, _, arguments, _)| arguments)
}

fn type_arguments(input: Input<'_>) -> Parsed<'_, Vec<Type>> {
    after_lifetimes(ty)(input)
}

fn named_type<'a, T>(build: impl Fn(NamedType) -> T) -> impl Parser<'a, T> {
    let parts = (qualified_name, optional(type_arguments));
    sequence(parts, move |(name, arguments)| {
        build(NamedType {
            name,
            arguments: arguments.unwrap_or_default(),
        })
    })
}

fn object(input: Input<'_>) -> Parsed<'_, Box<Object>> {
    let implemented = (optional(every_lifetime), named_type(identity));
    let implemented = sequence(implemented, |(_, implemented)| implemented);
    let another = either((map(lifetime, |()| None), map(&implemented, Some)));
    let another = sequence((symbol("+"), another), |(_, another)| another);
    let outlived = many(sequence((lifetime, symbol("+")), |_| ()));
    let parts = (keyword("dyn"), outlived, &implemented, many(another));
    sequence(parts, |(_, _, of, more)| {
        let more = more.into_iter().flatten().collect();
        Box::new(Object { of, more })
    })(input)
}

fn type_of_elements(input: Input<'_>) -> Parsed<'_, Box<Type>> {
    let parts = (symbol("["), nested(ty), symbol("]"));
    sequence(parts, |(_, element, _)| Box::new(element))(input)
}

fn tuple_behind_reference(input: Input<'_>) -> Parsed<'_, Type> {
    let parts = sequence((line, parenthesized(ty)), |(line, parts)| match parts {
        Parenthesized::Grouped(_) => {
            let construct = "type in parentheses after";
            let name = "&".to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
        Parenthesized::Nothing => Ok(Type::ReferenceToUnit { line }),
        Parenthesized::Tuple(parts) => {
            let parts = Box::new(parts);
            Ok(Type::ReferenceToTuple { line, parts })
        }
    });
    checked(parts)(input)
}

fn referred(input: Input<'_>) -> Parsed<'_, Type> {
    let referred = either((
        sequence((line, type_of_elements), |(line, element)| Type::Slice {
            line,
            element,
        }),
        tuple_behind_reference,
        map(object, Type::ReferenceToObject),
        sequence((line, keyword("_")), |(line, ())| {
            Type::ReferenceToOmitted { line }
        }),
        named_type(|named| Type::Reference(Box::new(named))),
    ));
    expecting("a name", referred)(input)
}

enum Mutable {
    Slice(Box<Type>),
    Type(Box<Type>),
}

fn behind_reference(input: Input<'_>) -> Parsed<'_, Type> {
    let slice = map(type_of_elements, Mutable::Slice);
    let to = map(nested(ty), |to| Mutable::Type(Box::new(to)));
    let mutable = (line, keyword("mut"), either((slice, to)));
    let mutable = sequence(mutable, |(line, _, to)| match to {
        Mutable::Slice(element) => Type::MutableReferenceToSlice { line, element },
        Mutable::Type(to) => Type::MutableReference { line, to },
    });
    either((mutable, referred))(input)
}

fn reference(input: Input<'_>) -> Parsed<'_, Type> {
    let parts = (symbol("&"), optional(lifetime), behind_reference);
    sequence(parts, |(_, _, referred)| referred)(input)
}

enum End {
    Statement,
    Block,
}

enum Part {
    Uses(Vec<Use>),
    Constant(Constant),
    Statement(Box<Statement>),
    Unit(Expr),
}

impl From<(Vec<Option<Part>>, Option<Box<Expr>>)> for Block {
    fn from((parts, value): (Vec<Option<Part>>, Option<Box<Expr>>)) -> Self {
        let mut parts: Vec<Part> = parts.into_iter().flatten().collect();
        let (value, last) = match (value, parts.pop()) {
            (None, Some(Part::Unit(expr))) => (Some(Box::new(expr)), None),
            unchanged => unchanged,
        };
        let block = Block {
            uses: Vec::new(),
            constants: Vec::new(),
            statements: Vec::new(),
            value,
        };
        let parts = parts.into_iter().chain(last);
        parts.fold(block, |mut block, part| {
            match part {
                Part::Uses(uses) => block.uses.extend(uses),
                Part::Constant(constant) => block.constants.push(constant),
                Part::Statement(statement) => block.statements.push(*statement),
                Part::Unit(expr) => block.statements.push(Statement::Unit(expr)),
            }
            block
        })
    }
}

const ITEM_IN_FUNCTION: [&str; 13] = [
    "async", "const", "enum", "extern", "fn", "impl", "mod", "pub", "static", "struct", "trait",
    "type", "unsafe",
];

fn block(input: Input<'_>) -> Parsed<'_, Block> {
    let ty = sequence((symbol(":"), ty), |(_, ty)| ty);
    let otherwise = sequence((keyword("else"), block), |(_, otherwise)| otherwise);
    let init = (symbol("="), expr, optional(otherwise));
    let init = sequence(init, |(_, value, otherwise)| Init { value, otherwise });
    let binding = sequence(
        (
            keyword("let"),
            pattern,
            optional(ty),
            optional(init),
            symbol(";"),
        ),
        |(_, pattern, ty, init, _)| {
            let pattern = Box::new(pattern);
            let binding = Statement::Let(Let { pattern, ty, init });
            ControlFlow::Continue(Part::Statement(Box::new(binding)))
        },
    );
    let end = either((
        map(symbol(";"), |()| End::Statement),
        map(symbol("}"), |()| End::Block),
    ));
    let end = expecting("}", end);
    let ended = |(expr, end)| match end {
        End::Statement => {
            ControlFlow::Continue(Part::Statement(Box::new(Statement::Expression(expr))))
        }
        End::Block => ControlFlow::Break(Some(Box::new(expr))),
    };
    let members = sequence((steps_after_block, ahead(&end)), |(steps, ())| steps);
    let steps = map(optional(members), Option::unwrap_or_default);
    let unit = |(expr, end)| match end {
        None => ControlFlow::Continue(Part::Unit(expr)),
        Some(end) => ended((expr, end)),
    };
    let whole = sequence((chain(whole, steps, member), optional(&end)), unit);
    let value = sequence((expr, &end), ended);
    let start = map(start, |start| {
        start.map_break(|whole| ControlFlow::Continue(Part::Unit(whole)))
    });
    let started = unless_break(start, |first| followed(expr_after(first), &end, ended));
    let empty = map(symbol("}"), |()| ControlFlow::Break(None));
    let uses = map(uses, |uses| ControlFlow::Continue(Part::Uses(uses)));
    let constant = sequence((keyword("const"), constant), |(_, constant)| constant);
    let constant = map(either((constant, fixed)), |constant| {
        ControlFlow::Continue(Part::Constant(constant))
    });
    let part = either((either((uses, constant)), binding, whole, started, value));
    let kept = map(&part, |part| part.map_continue(Some));
    let item = (ahead(keyword_among(&ITEM_IN_FUNCTION)), left_out_item);
    let item = sequence(item, |_| ControlFlow::Continue(None));
    let other = map(&part, |part| {
        part.map_continue(|_| None).map_break(|_| None)
    });
    let left_out = either((item, other));
    let part = dependent(presence, move |presence, input| match presence {
        Presence::Kept(()) => kept(input),
        Presence::LeftOut => left_out(input),
    });
    let part = either((empty, map(part, |(_, part)| part)));
    let parts = nested(until_break(expecting("an expression", part)));
    let block = (symbol("{"), inner_attributes, parts);
    let block = sequence(block, |(_, _, parts)| Block::from(parts));
    block(input)
}

fn start(input: Input<'_>) -> Parsed<'_, ControlFlow<Expr, Expr>> {
    let goes_on = either((symbol("."), symbol("?"), symbol(";")));
    let goes_on = optional(ahead(goes_on));
    let start = (line, with_name(values_or_arguments), goes_on);
    let start = sequence(start, |(line, named, goes_on)| {
        let located = |kind| Expr { line, kind };
        match (named, goes_on) {
            (Named::Other(kind), _) => ControlFlow::Continue(located(kind)),
            (Named::Braced(invoked), Some(())) => {
                ControlFlow::Continue(located(Kind::Macro(invoked)))
            }
            (Named::Braced(invoked), None) => ControlFlow::Break(located(Kind::Macro(invoked))),
        }
    });
    start(input)
}

fn whole(input: Input<'_>) -> Parsed<'_, Expr> {
    sequence((line, with_block), |(line, kind)| Expr { line, kind })(input)
}

fn with_block(input: Input<'_>) -> Parsed<'_, Kind> {
    either((condition, matching, looping, map(block, Kind::Block)))(input)
}

fn looping(input: Input<'_>) -> Parsed<'_, Kind> {
    let label = sequence((label, symbol(":")), |(label, ())| label);
    let conditions = map(nested(conditions_before_block), Box::new);
    let over = map(nested(expr_before_block), Box::new);
    let form = either((
        map(keyword("loop"), |()| LoopForm::Endless),
        sequence((keyword("while"), conditions), |(_, conditions)| {
            LoopForm::While(conditions)
        }),
        sequence(
            (keyword("for"), alternatives, keyword("in"), over),
            |(_, pattern, _, over)| {
                let pattern = Box::new(pattern);
                LoopForm::For { pattern, over }
            },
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
        let guard = sequence((keyword("if"), nested(expr)), |(_, guard)| guard);
        let end = optional(symbol(","));
        let parts = (alternatives, optional(guard), symbol("=>"), value, end);
        let arm = sequence(parts, |(alternatives, guard, _, value, _)| Arm {
            alternatives,
            guard,
            value,
        });
        arm(input)
    };
    let arm = attributed(arm);
    let arms = sequence((&arm, many(&arm)), |(first, more)| {
        first
            .into_iter()
            .chain(more.into_iter().flatten())
            .collect()
    });
    let arms = either((map(ahead(symbol("}")), |()| Vec::new()), arms));
    let arms = enclosed("{", arms, "}");
    let subject = map(nested(expr_before_block), Box::new);
    let matching = sequence((keyword("match"), subject, arms), |(_, subject, arms)| {
        Kind::Match { subject, arms }
    });
    matching(input)
}

enum Unsigned {
    Integer((u128, Option<String>)),
    Float(Float),
}

fn literal(input: Input<'_>) -> Parsed<'_, Literal> {
    let unsigned = either((map(integer, Unsigned::Integer), map(float, Unsigned::Float)));
    let number = sequence((optional(symbol("-")), unsigned), |(minus, unsigned)| {
        let sign = minus.map_or(Sign::Positive, |()| Sign::Negative);
        match (unsigned, sign) {
            (Unsigned::Integer((magnitude, suffix)), _) => Literal::Integer(Number {
                sign,
                magnitude,
                suffix,
            }),
            (Unsigned::Float(float), Sign::Positive) => Literal::Float(float),
            (Unsigned::Float(float), Sign::Negative) => Literal::Float(Float {
                written: format!("-{}", float.written),
                value: float.value.compared_below_zero(),
                suffix: float.suffix,
            }),
        }
    });
    let literal = either((
        number,
        map(character, Literal::Character),
        map(byte, Literal::Byte),
    ));
    literal(input)
}

fn another(input: Input<'_>) -> Parsed<'_, Pattern> {
    sequence((symbol("|"), pattern), |(_, pattern)| pattern)(input)
}

fn alternatives(input: Input<'_>) -> Parsed<'_, AtLeastOne<Pattern>> {
    let alternatives = sequence(
        (optional(symbol("|")), pattern, many(another)),
        |(_, first, more)| AtLeastOne { first, more },
    );
    expecting("a pattern", alternatives)(input)
}

fn inside_of_reference(input: Input<'_>) -> Parsed<'_, Box<Pattern>> {
    map(nested(pattern), Box::new)(input)
}

fn behind(input: Input<'_>) -> Parsed<'_, PatternForm> {
    let mutable = sequence((keyword("mut"), inside_of_reference), |(_, inside)| inside);
    either((
        map(mutable, PatternForm::MutableReference),
        map(inside_of_reference, PatternForm::Reference),
    ))(input)
}

fn inside_of_name(input: Input<'_>) -> Parsed<'_, Box<Pattern>> {
    let parts = (symbol("@"), nested(pattern));
    sequence(parts, |(_, inside)| Box::new(inside))(input)
}

impl PatternForm {
    fn below(limit: Limit, end: RangeEnd) -> Self {
        let start = None;
        PatternForm::Range(Range::To { start, limit, end })
    }

    fn captured(capture: Capture, name: Name, inside: Option<Box<Pattern>>) -> Self {
        let line = name.line;
        let form = PatternForm::Wildcard;
        PatternForm::Captured {
            capture,
            name: name.text,
            inside: inside.unwrap_or_else(|| Box::new(Pattern { line, form })),
        }
    }
}

fn capture(input: Input<'_>) -> Parsed<'_, Capture> {
    let capture = either((
        map(keyword("mut"), |()| Capture::Value),
        sequence(
            (keyword("ref"), optional(keyword("mut"))),
            |(_, mutable)| mutable.map_or(Capture::Reference, |()| Capture::MutableReference),
        ),
    ));
    capture(input)
}

enum AfterStart {
    Captured(Box<Pattern>),
    Path(Vec<Name>, AfterPattern),
}

enum AfterPattern {
    Nothing,
    Fields(FieldPatterns),
    Range(Option<(Limit, RangeEnd)>),
}

fn range_end(input: Input<'_>) -> Parsed<'_, RangeEnd> {
    let path = sequence((start_of_path, many(after_name)), |(first, more)| {
        RangeEnd::Path(Path::from((first, more)))
    });
    let end = either((map(literal, RangeEnd::Literal), path));
    expecting("a literal or a constant", end)(input)
}

fn after_start_of_range<'a, End>(
    end: impl Parser<'a, End>,
) -> impl Parser<'a, Option<(Limit, End)>> {
    move |input| {
        let after_start = either((
            sequence((symbol("..="), &end), |(_, end)| {
                Some((Limit::Included, end))
            }),
            sequence((symbol(".."), optional(&end)), |(_, end)| {
                end.map(|end| (Limit::Excluded, end))
            }),
        ));
        after_start(input)
    }
}

fn range_from<End>(start: End, end: Option<(Limit, End)>) -> Range<End> {
    match end {
        None => Range::From(start),
        Some((limit, end)) => {
            let start = Some(start);
            Range::To { start, limit, end }
        }
    }
}

fn range_without_start<End>(end: Option<(Limit, End)>) -> Extent<End> {
    match end {
        None => Extent::Whole,
        Some((limit, end)) => {
            let start = None;
            Extent::Within(Range::To { start, limit, end })
        }
    }
}

fn listed(input: Input<'_>) -> Parsed<'_, Listed<AtLeastOne<Pattern>>> {
    let below_or_rest = sequence(
        (
            line,
            symbol(".."),
            optional(sequence((range_end, many(another)), identity)),
        ),
        |(line, (), end)| match end {
            None => Listed::Rest,
            Some((end, more)) => {
                let form = PatternForm::below(Limit::Excluded, end);
                let first = Pattern { line, form };
                Listed::Field(AtLeastOne { first, more })
            }
        },
    );
    either((below_or_rest, map(alternatives, Listed::Field)))(input)
}

fn listed_in_parentheses(input: Input<'_>) -> Parsed<'_, PatternForm> {
    let parts = parenthesized(listed);
    map(parts, |parts| match parts {
        Parenthesized::Nothing => PatternForm::Tuple(Vec::new()),
        Parenthesized::Grouped(Listed::Field(inside)) => PatternForm::Grouped(Box::new(inside)),
        Parenthesized::Grouped(Listed::Rest) => PatternForm::Tuple(vec![Listed::Rest]),
        Parenthesized::Tuple(parts) => PatternForm::Tuple(parts.into_iter().collect()),
    })(input)
}

fn pattern(input: Input<'_>) -> Parsed<'_, Pattern> {
    let referred = sequence((symbol("&"), behind), |(_, form)| form);
    let referred_twice = sequence((line, symbol("&&"), behind), |(line, _, form)| {
        PatternForm::Reference(Box::new(Pattern { line, form }))
    });
    let literals = (literal, optional(after_start_of_range(range_end)));
    let literals = sequence(literals, |(start, after)| match after {
        None => PatternForm::Literal(start),
        Some(end) => PatternForm::Range(range_from(RangeEnd::Literal(start), end)),
    });
    let without_start = either((
        sequence((symbol("..="), range_end), |(_, end)| {
            PatternForm::below(Limit::Included, end)
        }),
        sequence((symbol(".."), range_end), |(_, end)| {
            PatternForm::below(Limit::Excluded, end)
        }),
    ));
    let rest = || symbol("..");
    let tuple = enclosed("(", separated(listed, symbol(",")), ")");
    let inside = || sequence((symbol(":"), alternatives), |(_, inside)| inside);
    let at_position = sequence((position, inside()), Listed::Field);
    let field = sequence((name, optional(inside())), |(name, inside)| {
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
    let with_capture = sequence((capture, name), |(capture, name)| {
        let field = Name {
            line: name.line,
            text: name.text.clone(),
        };
        let first = Pattern {
            line: name.line,
            form: PatternForm::captured(capture, name, None),
        };
        let more = Vec::new();
        Listed::Field((field, AtLeastOne { first, more }))
    });
    let with_name = either((
        map(rest(), |()| Listed::Rest),
        with_capture,
        field,
        at_position,
    ));
    let with_names = listed_with_attributes(with_name);
    let fields = either((
        map(tuple, Fields::Tuple),
        map(enclosed("{", with_names, "}"), Fields::Named),
    ));
    let with_keyword = sequence(
        (capture, name, optional(inside_of_name)),
        |(capture, name, inside)| PatternForm::captured(capture, name, inside),
    );
    let range = map(after_start_of_range(range_end), AfterPattern::Range);
    let after = optional(either((map(fields, AfterPattern::Fields), range)));
    let parts = sequence((many(after_name), after), |(more, after)| {
        AfterStart::Path(more, after.unwrap_or(AfterPattern::Nothing))
    });
    let after = either((map(inside_of_name, AfterStart::Captured), parts));
    let named = sequence((start_of_path, after), |(first, after)| {
        let (more, after) = match after {
            AfterStart::Path(more, after) => (more, after),
            AfterStart::Captured(inside) => {
                return PatternForm::captured(Capture::Itself, first, Some(inside));
            }
        };
        let path = Path::from((first, more));
        let fields = match after {
            AfterPattern::Nothing if path.of.is_none() => {
                return PatternForm::Binding(path.last.name.text);
            }
            AfterPattern::Nothing => Fields::Unit,
            AfterPattern::Fields(fields) => fields,
            AfterPattern::Range(end) => {
                return PatternForm::Range(range_from(RangeEnd::Path(path), end));
            }
        };
        PatternForm::Path { path, fields }
    });
    let form = either((
        either((
            map(keyword("_"), |()| PatternForm::Wildcard),
            map(keyword("true"), |()| PatternForm::Bool(true)),
            map(keyword("false"), |()| PatternForm::Bool(false)),
            map(string, PatternForm::Text),
        )),
        either((literals, without_start)),
        with_keyword,
        either((referred, referred_twice)),
        listed_in_parentheses,
        named,
    ));
    let pattern = sequence((line, form), |(line, form)| Pattern { line, form });
    expecting("a pattern", pattern)(input)
}

fn condition(input: Input<'_>) -> Parsed<'_, Kind> {
    let chained = sequence((line, condition), |(line, kind)| Block {
        uses: Vec::new(),
        constants: Vec::new(),
        statements: Vec::new(),
        value: Some(Box::new(Expr { line, kind })),
    });
    let otherwise = nested(either((chained, block)));
    let otherwise = sequence((keyword("else"), otherwise), |(_, otherwise)| otherwise);
    let nothing = || Block {
        uses: Vec::new(),
        constants: Vec::new(),
        statements: Vec::new(),
        value: None,
    };
    let condition = sequence(
        (
            keyword("if"),
            nested(conditions_before_block),
            block,
            optional(otherwise),
        ),
        |(_, conditions, then, otherwise)| Kind::If {
            conditions: Box::new(conditions),
            then,
            otherwise: otherwise.unwrap_or_else(nothing),
        },
    );
    condition(input)
}

type Conditions = AtLeastOne<Condition>;

fn and(mut conditions: Conditions, next: Condition) -> Conditions {
    match (conditions.first, next) {
        (Condition::Holds(left), Condition::Holds(right)) if conditions.more.is_empty() => {
            let operator = Operator::Logical(Logical::And);
            conditions.first = Condition::Holds(binary(left, (operator, right)));
        }
        (first, next) => {
            conditions.first = first;
            conditions.more.push(next);
        }
    }
    conditions
}

fn or(conditions: Conditions, (line, right): (usize, Expr)) -> Result<Conditions, Error> {
    match conditions.first {
        Condition::Holds(left) if conditions.more.is_empty() => {
            let operator = Operator::Logical(Logical::Or);
            let first = Condition::Holds(binary(left, (operator, right)));
            let more = conditions.more;
            Ok(AtLeastOne { first, more })
        }
        _ => {
            let construct = "operator beside a condition with let";
            let name = "||".to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
    }
}

fn conditions_before_block(input: Input<'_>) -> Parsed<'_, Conditions> {
    let holds = level(comparison, operand_before_block);
    let value = nested(&holds);
    let bound = (keyword("let"), alternatives, symbol("="), value);
    let bound = sequence(bound, |(_, alternatives, _, value)| {
        Condition::Matches(Box::new(Matched {
            alternatives,
            value,
        }))
    });
    let condition = either((bound, map(&holds, Condition::Holds)));
    let next = sequence((symbol("&&"), &condition), |(_, next)| next);
    let first = map(&condition, |first| {
        let more = Vec::new();
        AtLeastOne { first, more }
    });
    let joined = chain(first, many(next), and);
    let right = level(conjunction, operand_before_block);
    let next = sequence((line, symbol("||"), right), |(line, _, right)| {
        (line, right)
    });
    let conditions = chain(
        map(joined, Ok),
        many(next),
        |conditions: Result<Conditions, Error>, right| or(conditions?, right),
    );
    checked(conditions)(input)
}

fn expr(input: Input<'_>) -> Parsed<'_, Expr> {
    let end = map(end_of_range, Box::new);
    let without_start = (line, after_start_of_range(end));
    let without_start = sequence(without_start, |(line, end)| {
        let kind = Kind::Range(range_without_start(end));
        Expr { line, kind }
    });
    let value = continued(operand, |first| assignment(first, operand, end_of_range));
    either((without_start, value))(input)
}

fn expr_after(first: Parsed<'_, Expr>) -> Parsed<'_, Expr> {
    let first = extended(first, many(step_after_value), member);
    assignment(first, operand, end_of_range)
}

fn expr_before_block(input: Input<'_>) -> Parsed<'_, Expr> {
    let next = operand_before_block;
    continued(next, |first| {
        assignment(first, next, end_of_range_before_block)
    })(input)
}

fn end_of_range(input: Input<'_>) -> Parsed<'_, Expr> {
    expecting("the end of the range", level(operators, operand))(input)
}

fn end_of_range_before_block(input: Input<'_>) -> Parsed<'_, Expr> {
    let is_there = ahead(token("the end of the range", |next| {
        (next.text != "{").then_some(())
    }));
    let end = level(operators, operand_before_block);
    let end = sequence((is_there, end), |((), end)| end);
    expecting("the end of the range", end)(input)
}

type Rule<T> = for<'a> fn(Input<'a>) -> Parsed<'a, T>;

fn level<'a>(
    after: impl Fn(Parsed<'a, Expr>, Rule<Expr>) -> Parsed<'a, Expr>,
    operand: Rule<Expr>,
) -> impl Parser<'a, Expr> {
    continued(operand, move |first| after(first, operand))
}

fn operand(input: Input<'_>) -> Parsed<'_, Expr> {
    unary(named, operand, expr, input)
}

fn operand_before_block(input: Input<'_>) -> Parsed<'_, Expr> {
    unary(
        named_before_block,
        operand_before_block,
        expr_before_block,
        input,
    )
}

fn named(input: Input<'_>) -> Parsed<'_, Kind> {
    map(with_name(values_or_arguments), Kind::from)(input)
}

fn named_before_block(input: Input<'_>) -> Parsed<'_, Kind> {
    map(with_name(fields_in_parentheses), Kind::from)(input)
}

fn values_or_arguments(input: Input<'_>) -> Parsed<'_, AfterPath> {
    either((values, fields_in_parentheses))(input)
}

fn fields_in_parentheses(input: Input<'_>) -> Parsed<'_, AfterPath> {
    map(arguments, |values| AfterPath::Fields(Fields::Tuple(values)))(input)
}

enum Named {
    Other(Kind),
    Braced(Macro),
}

impl From<Named> for Kind {
    fn from(named: Named) -> Self {
        match named {
            Named::Other(kind) => kind,
            Named::Braced(invoked) => Kind::Macro(invoked),
        }
    }
}

enum AfterPath {
    Fields(Fields<Expr, (Name, Expr)>),
    Update(Vec<(Name, Expr)>, Box<Expr>),
    Macro(Macro),
    Braced(Macro),
}

fn elements(input: Input<'_>) -> Parsed<'_, Elements> {
    let count = sequence((symbol(";"), expr), |(_, count)| AfterFirst::Count(count));
    let more = (symbol(","), listed_with_attributes(expr));
    let more = sequence(more, |(_, more)| AfterFirst::More(more));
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
    let with_attribute = (ahead(symbol("#")), listed_with_attributes(expr));
    let with_attribute = sequence(with_attribute, |(_, listed)| Elements::Listed(listed));
    let nothing = || Elements::Listed(Vec::new());
    let elements = optional(either((with_attribute, first)));
    map(elements, move |elements| elements.unwrap_or_else(nothing))(input)
}

enum AfterFirst {
    Count(Expr),
    More(Vec<Expr>),
}

impl From<Expr> for Argument {
    fn from(Expr { line, kind }: Expr) -> Self {
        let name = match &kind {
            Kind::Assign { place, .. } if let Kind::Local(name) = &place.kind => Some(name.clone()),
            _ => None,
        };
        let value = match (&name, kind) {
            (Some(_), Kind::Assign { value, .. }) => *value,
            (_, kind) => Expr { line, kind },
        };
        Argument { name, value }
    }
}

fn message(input: Input<'_>) -> Parsed<'_, Message> {
    let arguments = sequence(
        (symbol(","), separated(expr, symbol(","))),
        |(_, values)| values.into_iter().map(Argument::from).collect(),
    );
    let message = sequence((format, optional(arguments)), |(pieces, arguments)| {
        Message {
            pieces,
            arguments: arguments.unwrap_or_default(),
        }
    });
    message(input)
}

fn invocation<'a>(path: &Path, input: Input<'a>) -> Parsed<'a, AfterPath> {
    let inside = |input| inside_of_macro(path, input);
    let invocation = either((
        map(enclosed("(", inside, ")"), AfterPath::Macro),
        map(enclosed("[", inside, "]"), AfterPath::Macro),
        map(enclosed("{", inside, "}"), AfterPath::Braced),
    ));
    invocation(input)
}

fn inside_of_macro<'a>(path: &Path, input: Input<'a>) -> Parsed<'a, Macro> {
    let closing = ahead(either((symbol(")"), symbol("]"), symbol("}"))));
    let empty = map(closing, |()| None);
    let optional_message = either((empty, map(message, Some)));
    let print = |stream, ending| {
        let print = map(&optional_message, |message| Macro::Print {
            stream,
            ending,
            message: message.unwrap_or_default(),
        });
        print(input)
    };
    match path.segments()[..] {
        ["vec"] => map(elements, Macro::Vec)(input),
        ["format"] => map(message, Macro::Format)(input),
        ["print"] => print(Stream::Output, Ending::Open),
        ["println"] => print(Stream::Output, Ending::Line),
        ["eprint"] => print(Stream::Error, Ending::Open),
        ["eprintln"] => print(Stream::Error, Ending::Line),
        ["panic"] => {
            let explicit = || Message {
                pieces: vec![Piece::Text("explicit panic".to_string())],
                arguments: Vec::new(),
            };
            map(optional_message, |message| {
                Macro::Panic(message.unwrap_or_else(explicit))
            })(input)
        }
        ["matches"] => {
            let guard = sequence((keyword("if"), expr), |(_, guard)| Box::new(guard));
            let end = optional(symbol(","));
            let parts = (expr, symbol(","), alternatives, optional(guard), end);
            let matches = sequence(parts, |(value, _, alternatives, guard, _)| Macro::Matches {
                matched: Box::new(Matched {
                    alternatives,
                    value,
                }),
                guard,
            });
            matches(input)
        }
        _ => map(unread, |()| Macro::Other(path.to_string()))(input),
    }
}

fn with_name<'a>(values: impl Parser<'a, AfterPath>) -> impl Parser<'a, Named> {
    let arguments = map(type_arguments, AfterColons::Arguments);
    let segment = either((arguments, map(either((name, outer)), AfterColons::Name)));
    let segment = sequence((symbol("::"), segment), |(_, segment)| segment);
    let path = sequence((start_of_path, many(segment)), |(first, more)| {
        let start = NamedPath::from(first);
        let more = more.into_iter();
        Path::from(more.fold(start, |path, segment| match segment {
            AfterColons::Arguments(arguments) => {
                let last = Segment {
                    arguments,
                    ..path.last
                };
                NamedPath { last, ..path }
            }
            AfterColons::Name(name) => NamedPath {
                last: name.into(),
                of: Some(path.into()),
            },
        }))
    });
    let implementor = sequence(
        (
            symbol("<"),
            ty,
            keyword("as"),
            named_type(identity),
            symbol(">"),
        ),
        |(_, ty, _, implemented, _)| {
            let ty = Box::new(ty);
            PathOwner::Implementor { ty, implemented }
        },
    );
    let of_implementor = (implementor, symbol("::"), name);
    let of_implementor = sequence(of_implementor, |(implementor, _, name)| Path {
        last: name.into(),
        of: Some(implementor),
    });
    let path = either((of_implementor, path));
    let with_after = dependent(path, move |path, input| {
        let invocation = |input| invocation(path, input);
        let invoked = sequence((symbol("!"), invocation), |(_, invoked)| invoked);
        optional(either((invoked, &values)))(input)
    });
    map(with_after, |(path, after)| {
        let fields = match after {
            Some(AfterPath::Braced(invoked)) => return Named::Braced(invoked),
            Some(AfterPath::Macro(invoked)) => return Named::Other(Kind::Macro(invoked)),
            Some(AfterPath::Update(fields, base)) => {
                return Named::Other(Kind::Update { path, fields, base });
            }
            Some(AfterPath::Fields(fields)) => fields,
            None if path.of.is_none() && path.last.arguments.is_empty() => {
                return Named::Other(Kind::Local(path.last.name.text));
            }
            None => Fields::Unit,
        };
        Named::Other(Kind::Path { path, fields })
    })
}

enum AfterColons {
    Name(Name),
    Arguments(Vec<Type>),
}

struct NamedPath {
    of: Option<NamedType>,
    last: Segment,
}

impl From<NamedPath> for NamedType {
    fn from(NamedPath { of, last }: NamedPath) -> Self {
        let Segment { name, arguments } = last;
        let Some(of) = of else {
            let name = (name, Vec::new()).into();
            return NamedType { name, arguments };
        };
        let mut qualifier = of.name.qualifier;
        qualifier.push(of.name.name);
        NamedType {
            name: QualifiedName {
                line: of.name.line,
                qualifier,
                name: name.text,
            },
            arguments: of.arguments.into_iter().chain(arguments).collect(),
        }
    }
}

impl From<NamedPath> for Path {
    fn from(NamedPath { of, last }: NamedPath) -> Self {
        let of = of.map(PathOwner::Named);
        Path { of, last }
    }
}

impl From<(Name, Vec<Name>)> for Path {
    fn from((first, more): (Name, Vec<Name>)) -> Self {
        let start = NamedPath::from(first);
        let more = more.into_iter();
        Path::from(more.fold(start, |path, name| NamedPath {
            of: Some(path.into()),
            last: name.into(),
        }))
    }
}

impl From<Name> for NamedPath {
    fn from(name: Name) -> Self {
        let last = name.into();
        NamedPath { of: None, last }
    }
}

impl From<Name> for Path {
    fn from(name: Name) -> Self {
        NamedPath::from(name).into()
    }
}

impl From<Name> for Segment {
    fn from(name: Name) -> Self {
        let arguments = Vec::new();
        Segment { name, arguments }
    }
}

fn range<'a>(first: Parsed<'a, Expr>, next: Rule<Expr>, end: Rule<Expr>) -> Parsed<'a, Expr> {
    let rest = optional(after_start_of_range(end));
    extended(operators(first, next), rest, |start, end| {
        let line = start.line;
        let end = end.map(|(limit, end)| (limit, Box::new(end)));
        let range = range_from(Box::new(start), end);
        let kind = Kind::Range(Extent::Within(range));
        Expr { line, kind }
    })
}

fn assignment<'a>(first: Parsed<'a, Expr>, next: Rule<Expr>, end: Rule<Expr>) -> Parsed<'a, Expr> {
    let of_bits = |operator| move |()| Some(Arithmetic::Bitwise(operator));
    let of_bits = either((
        map(symbol("&="), of_bits(Bitwise::And)),
        map(symbol("|="), of_bits(Bitwise::Or)),
        map(symbol("^="), of_bits(Bitwise::ExclusiveOr)),
    ));
    let shift = |direction| move |()| Some(Arithmetic::Shift(direction));
    let shift_right = sequence((symbol(">>="), symbol(">="), symbol("=")), |_| ());
    let of_shifts = either((
        map(symbol("<<="), shift(Direction::Left)),
        map(shift_right, shift(Direction::Right)),
    ));
    let of_numbers = either((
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
    let assigning = either((map(symbol("="), |()| None), of_numbers, of_bits, of_shifts));
    let value = continued(next, |first| assignment(first, next, end));
    let value = nested(value);
    extended(
        range(first, next, end),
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
    )
}

fn calculation(left: Expr, (operator, right): (Arithmetic, Expr)) -> Expr {
    let line = left.line;
    let [left, right] = [left, right].map(Box::new);
    let kind = Kind::Arithmetic {
        operator,
        left,
        right,
    };
    Expr { line, kind }
}

fn cast(operand: Parsed<'_, Expr>) -> Parsed<'_, Expr> {
    extended(
        operand,
        many(sequence(
            (keyword("as"), expecting("a type", ty)),
            |(_, target)| target,
        )),
        |operand, target| {
            let line = operand.line;
            let operand = Box::new(operand);
            let kind = Kind::Cast { operand, target };
            Expr { line, kind }
        },
    )
}

fn arithmetic<'a>(
    operators: &[Rule<Arithmetic>],
    first: Parsed<'a, Expr>,
    next: Rule<Expr>,
) -> Parsed<'a, Expr> {
    let [operator, tighter @ ..] = operators else {
        return cast(first);
    };
    let tighter = |first, next| arithmetic(tighter, first, next);
    let steps = many(sequence((operator, level(tighter, next)), identity));
    extended(tighter(first, next), steps, calculation)
}

const ARITHMETIC_FROM_THE_LOOSEST: [Rule<Arithmetic>; 6] = [
    |input| {
        let or = Arithmetic::Bitwise(Bitwise::Or);
        map(symbol("|"), |()| or)(input)
    },
    |input| {
        let exclusive_or = Arithmetic::Bitwise(Bitwise::ExclusiveOr);
        map(symbol("^"), |()| exclusive_or)(input)
    },
    |input| {
        let and = Arithmetic::Bitwise(Bitwise::And);
        map(symbol("&"), |()| and)(input)
    },
    |input| {
        let right = sequence((symbol(">>"), symbol(">")), |_| ());
        let shifting = either((
            map(symbol("<<"), |()| Arithmetic::Shift(Direction::Left)),
            map(right, |()| Arithmetic::Shift(Direction::Right)),
        ));
        shifting(input)
    },
    |input| {
        let adding = either((
            map(symbol("+"), |()| Arithmetic::Add),
            map(symbol("-"), |()| Arithmetic::Subtract),
        ));
        adding(input)
    },
    |input| {
        let multiplying = either((
            map(symbol("*"), |()| Arithmetic::Multiply),
            map(symbol("/"), |()| Arithmetic::Divide(Division::Quotient)),
            map(symbol("%"), |()| Arithmetic::Divide(Division::Remainder)),
        ));
        multiplying(input)
    },
];

fn binary(left: Expr, (operator, right): (Operator, Expr)) -> Expr {
    let line = left.line;
    let [left, right] = [left, right].map(Box::new);
    let kind = Kind::Binary {
        operator,
        left,
        right,
    };
    Expr { line, kind }
}

fn comparison(first: Parsed<'_, Expr>, next: Rule<Expr>) -> Parsed<'_, Expr> {
    let arithmetic = |first, next| arithmetic(&ARITHMETIC_FROM_THE_LOOSEST, first, next);
    let equality = |equality| move |()| Operator::Equality(equality);
    let ordering = |ordering| move |()| Operator::Ordering(ordering);
    let greater_equal = sequence((symbol(">="), symbol("=")), |_| ());
    let comparing = either((
        map(symbol("=="), equality(Equality::Equal)),
        map(symbol("!="), equality(Equality::NotEqual)),
        map(symbol("<"), ordering(Ordering::Less)),
        map(symbol("<="), ordering(Ordering::LessEqual)),
        map(symbol(">"), ordering(Ordering::Greater)),
        map(greater_equal, ordering(Ordering::GreaterEqual)),
    ));
    let step = optional(sequence((comparing, level(arithmetic, next)), identity));
    extended(arithmetic(first, next), step, binary)
}

fn conjunction(first: Parsed<'_, Expr>, next: Rule<Expr>) -> Parsed<'_, Expr> {
    let and = map(symbol("&&"), |()| Operator::Logical(Logical::And));
    let steps = many(sequence((and, level(comparison, next)), identity));
    extended(comparison(first, next), steps, binary)
}

fn operators(first: Parsed<'_, Expr>, next: Rule<Expr>) -> Parsed<'_, Expr> {
    let or = map(symbol("||"), |()| Operator::Logical(Logical::Or));
    let steps = many(sequence((or, level(conjunction, next)), identity));
    extended(conjunction(first, next), steps, binary)
}

fn unary(
    named: Rule<Kind>,
    operand: Rule<Expr>,
    whole: Rule<Expr>,
    input: Input<'_>,
) -> Parsed<'_, Expr> {
    let after = || nested(operand);
    let value = || {
        let value = optional(nested(whole));
        map(value, |value| value.map(Box::new))
    };
    let parameter = (pattern, optional(sequence((symbol(":"), ty), |(_, ty)| ty)));
    let parameter = sequence(parameter, |(pattern, ty)| ClosureParameter { pattern, ty });
    let parameters = (symbol("|"), listed_with_attributes(parameter), symbol("|"));
    let parameters = either((
        map(symbol("||"), |()| Vec::new()),
        sequence(parameters, |(_, parameters, _)| parameters),
    ));
    let capturing = map(optional(keyword("move")), |moved| match moved {
        None => Capturing::AsUsed,
        Some(()) => Capturing::ByMove,
    });
    let located = sequence((line, block), |(line, block)| {
        let kind = Kind::Block(block);
        Expr { line, kind }
    });
    let with_result = sequence((result, located), |(result, body)| (Some(result), body));
    let body = nested(whole);
    let body = either((with_result, map(body, |body| (None, body))));
    let closure = sequence(
        (capturing, parameters, body),
        |(capturing, parameters, (result, body))| {
            Kind::Closure(Closure {
                capturing,
                parameters,
                result,
                body: Box::new(body),
            })
        },
    );
    let left = either((
        closure,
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
        sequence((symbol("!"), after()), |(_, operand)| {
            Kind::Not(Box::new(operand))
        }),
        sequence((symbol("-"), after()), |(_, operand)| {
            Kind::Negative(Box::new(operand))
        }),
        sequence(
            (symbol("&"), optional(keyword("mut")), after()),
            |(_, mutable, operand)| {
                let operand = Box::new(operand);
                match mutable {
                    None => Kind::Borrow(operand),
                    Some(()) => Kind::MutableBorrow(operand),
                }
            },
        ),
        sequence((symbol("*"), after()), |(_, operand)| {
            Kind::Dereference(Box::new(operand))
        }),
        left,
    ));
    let bool = either((
        map(keyword("true"), |()| Kind::Bool(true)),
        map(keyword("false"), |()| Kind::Bool(false)),
    ));
    let literal = either((
        bool,
        map(integer, |(magnitude, suffix)| Kind::Integer {
            magnitude,
            suffix,
        }),
        map(float, |Float { value, suffix, .. }| Kind::Float {
            value,
            suffix,
        }),
        map(character, Kind::Character),
        map(byte, Kind::Byte),
        map(string, Kind::Text),
    ));
    let kind = either((literal, with_block, named));
    let prefixed = sequence((line, prefixed), |(line, kind)| Expr { line, kind });
    let located = sequence((line, kind), |(line, kind)| Expr { line, kind });
    let parts = sequence((line, parenthesized(expr)), |(line, parts)| match parts {
        Parenthesized::Nothing => {
            let kind = Kind::Unit;
            Expr { line, kind }
        }
        Parenthesized::Grouped(inside) => inside,
        Parenthesized::Tuple(parts) => {
            let kind = Kind::Tuple(Box::new(parts));
            Expr { line, kind }
        }
    });
    let value = chain(either((parts, located)), many(step_after_value), member);
    expecting("an expression", either((prefixed, value)))(input)
}

enum Step {
    Call(Vec<Expr>),
    Method(Segment, Vec<Expr>),
    Field(Name),
    Try(usize),
    Index(Box<Expr>),
    Part(Extent<Box<Expr>>),
}

fn step(input: Input<'_>) -> Parsed<'_, Step> {
    let types = sequence((symbol("::"), type_arguments), |(_, types)| types);
    let called = sequence((optional(types), arguments), |(types, arguments)| {
        (types.unwrap_or_default(), arguments)
    });
    let named = sequence((name, optional(called)), |(name, called)| match called {
        Some((types, values)) => {
            let arguments = types;
            Step::Method(Segment { name, arguments }, values)
        }
        None => Step::Field(name),
    });
    let member = expecting("a name", either((named, map(position, Step::Field))));
    let member = sequence((symbol("."), member), |(_, member)| member);
    let question = sequence((line, symbol("?")), |(line, ())| Step::Try(line));
    either((question, member))(input)
}

fn step_after_value(input: Input<'_>) -> Parsed<'_, Step> {
    let end = map(level(operators, operand), Box::new);
    let after_start = optional(after_start_of_range(&end));
    let from_start = sequence((&end, after_start), |(start, end)| match end {
        None => Step::Index(start),
        Some(end) => Step::Part(Extent::Within(range_from(start, end))),
    });
    let without_start = map(after_start_of_range(&end), |end| {
        Step::Part(range_without_start(end))
    });
    let index = enclosed("[", either((without_start, from_start)), "]");
    either((step, index, map(arguments, Step::Call)))(input)
}

fn steps_after_block(input: Input<'_>) -> Parsed<'_, Vec<Step>> {
    let steps = sequence((step, many(step_after_value)), |(first, more)| {
        std::iter::once(first).chain(more).collect()
    });
    steps(input)
}

fn member(receiver: Expr, step: Step) -> Expr {
    let line = receiver.line;
    let receiver = Box::new(receiver);
    let kind = match step {
        Step::Call(arguments) => Kind::Call {
            callee: receiver,
            arguments,
        },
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
        Step::Index(index) => Kind::Index { receiver, index },
        Step::Part(extent) => Kind::Part { receiver, extent },
    };
    Expr { line, kind }
}

fn values(input: Input<'_>) -> Parsed<'_, AfterPath> {
    let value = sequence((symbol(":"), expr), |(_, value)| value);
    let field = sequence((name, optional(value)), |(name, value)| {
        let variable = || Expr {
            line: name.line,
            kind: Kind::Local(name.text.clone()),
        };
        let value = value.unwrap_or_else(variable);
        (name, value)
    });
    let at_position = sequence((position, symbol(":"), expr), |(name, _, value)| {
        (name, value)
    });
    let end = either((symbol(","), ahead(symbol("}"))));
    let field = attributed(either((field, at_position)));
    let field = sequence((field, end), |(field, ())| ControlFlow::Continue(field));
    let base = sequence((symbol(".."), expr, symbol("}")), |((), base, ())| {
        ControlFlow::Break(Some(Box::new(base)))
    });
    let end = map(symbol("}"), |()| ControlFlow::Break(None));
    let fields = nested(until_break(either((field, base, end))));
    let values = sequence((symbol("{"), fields), |(_, (fields, base))| {
        let fields = fields.into_iter().flatten().collect();
        match base {
            None => AfterPath::Fields(Fields::Named(fields)),
            Some(base) => AfterPath::Update(fields, base),
        }
    });
    values(input)
}

fn arguments(input: Input<'_>) -> Parsed<'_, Vec<Expr>> {
    enclosed("(", listed_with_attributes(expr), ")")(input)
}
