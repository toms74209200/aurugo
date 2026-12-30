mod after_end;
mod associated;
mod at_end;
mod capacities;
mod constants;
mod entry;
mod flow;
mod from_end;
mod generics;
mod inference;
mod names;
mod one_by_one;
mod unending;
mod unknowns;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::Hash;
use std::rc::Rc;

use crate::at_least_one::AtLeastOne;
use crate::error::{Error, Reason};
use crate::library::LibraryType;
use crate::modules::{ModuleId, Modules};
use crate::names::ExportedName;
use crate::parsed::{IntErrorKind, ParseError};
use crate::primitive::{Ability, Derived, Float, Integer, RangeKind, Units};
use crate::program::{
    ByHand, Constant, Content, Debugged, Definition, DerivedMethod, Function, FunctionId, Held,
    Holder, Interface, InterfaceMethod, NamedConstant, Need, Needed, ParameterId, ParameterName,
    PassedFunctions, Passing, Position, Program, Storage, StoredField, TooManyParts, TraitId, Type,
    TypeId, TypeParameter, Written, WrittenFields,
};
use crate::resolve::capacities::{AllUses, Uses};
use crate::resolve::constants::values::{Initializer, Values};
use crate::resolve::constants::{DeclaredConstant, Discriminant, Initialized, WrittenConstant};
use crate::resolve::entry::Entry;
use crate::resolve::generics::{
    BoundedParameter, Context, Keyed, LibraryTrait, Node, Of, Passed, bounds, compared_in,
    function_type, grouped, growing, in_keys, mentions, raised, spread,
};
use crate::resolve::inference::{Body, Itself, Resolved, TypedMethod, Written as WrittenItem};
use crate::resolve::names::{FreeFunction, NamedItem, Names, Namespace, Scope};
use crate::resolve::unknowns::{Inferred, Origin, SlotOf, Unknowns, Value, Within};
use crate::syntax;

#[derive(Clone, Copy)]
struct Types<'a> {
    names: &'a Names<'a>,
    scope: Scope<'a>,
    definitions: &'a [(ModuleId, &'a syntax::Definition)],
    written_traits: &'a [WrittenTrait<'a>],
    parameters: &'a [BoundedParameter],
    functions: &'a [(&'a str, Rc<Type>)],
    own: Option<Own<'a>>,
}

#[derive(Clone, Copy)]
struct Own<'a> {
    ty: TypeId,
    arguments: &'a [Rc<Type>],
}

enum WrittenParameter {
    Named(ParameterId),
    Omitted,
}

impl From<ParameterId> for WrittenParameter {
    fn from(id: ParameterId) -> Self {
        WrittenParameter::Named(id)
    }
}

#[derive(Debug, Clone, PartialEq)]
enum SignatureParameter {
    Named(ParameterId),
    Function(NamedFunction, Rc<Type>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct NamedFunction(usize);

impl From<ParameterId> for SignatureParameter {
    fn from(id: ParameterId) -> Self {
        SignatureParameter::Named(id)
    }
}

impl Type<SignatureParameter> {
    fn without_names(&self) -> Type {
        self.given(&|parameter| match parameter {
            SignatureParameter::Named(id) => Type::Parameter(*id),
            SignatureParameter::Function(_, function) => function.as_ref().clone(),
        })
    }
}

trait Parameter: From<ParameterId> {
    fn omitted(line: usize) -> Result<Self, Error>;

    fn is_omitted(&self) -> bool {
        false
    }

    fn function(_types: Types<'_>, _name: &syntax::QualifiedName) -> Option<Self> {
        None
    }

    fn inside(ty: Type<Self>) -> Result<Rc<Type<Self>>, TooManyParts> {
        ty.inside()
    }

    fn declared(&self, unknowns: &mut Unknowns<'_>, line: usize, within: Within) -> Inferred;
}

impl Parameter for ParameterId {
    fn omitted(line: usize) -> Result<Self, Error> {
        let construct = "type in a declaration";
        let name = "_".to_string();
        let reason = Reason::Meaning { construct, name };
        Err(Error { line, reason })
    }

    fn declared(&self, _unknowns: &mut Unknowns<'_>, _line: usize, within: Within) -> Inferred {
        within.argument(*self)
    }
}

impl Parameter for SignatureParameter {
    fn omitted(line: usize) -> Result<Self, Error> {
        ParameterId::omitted(line).map(SignatureParameter::Named)
    }

    fn function(types: Types<'_>, name: &syntax::QualifiedName) -> Option<Self> {
        let mut functions = types.functions.iter().zip((0..).map(NamedFunction));
        let ((_, function), id) = functions.find(|((of, _), _)| name.segments() == [*of])?;
        Some(SignatureParameter::Function(id, Rc::clone(function)))
    }

    fn inside(ty: Type<Self>) -> Result<Rc<Type<Self>>, TooManyParts> {
        ty.without_names().inside()?;
        Ok(Rc::new(ty))
    }

    fn declared(&self, unknowns: &mut Unknowns<'_>, line: usize, within: Within) -> Inferred {
        match self {
            SignatureParameter::Named(id) => within.argument(*id),
            SignatureParameter::Function(named, function) => {
                unknowns.named_function(line, (*named, function), within)
            }
        }
    }
}

impl Parameter for WrittenParameter {
    fn omitted(_line: usize) -> Result<Self, Error> {
        Ok(WrittenParameter::Omitted)
    }

    fn is_omitted(&self) -> bool {
        matches!(self, WrittenParameter::Omitted)
    }

    fn declared(&self, unknowns: &mut Unknowns<'_>, line: usize, within: Within) -> Inferred {
        match self {
            WrittenParameter::Named(id) => within.argument(*id),
            WrittenParameter::Omitted => {
                let origin = Origin {
                    line,
                    of: SlotOf::Omitted,
                };
                Inferred::Value(Value::Open(unknowns.slot(origin, None)))
            }
        }
    }
}

enum PathTarget<'p> {
    Item(NamedItem),
    Inside(NamedItem, &'p syntax::NamedType),
    OfImplementor(NamedItem, &'p syntax::NamedType, &'p syntax::Type),
    OfParameter(ParameterId),
}

impl<'a> Types<'a> {
    fn at(self, module: ModuleId) -> Self {
        let scope = module.into();
        Types { scope, ..self }
    }

    fn named(&self, namespace: Namespace, path: &[&str]) -> NamedItem {
        match self.own {
            Some(own) if path == ["Self"] => NamedItem::Defined(own.ty),
            _ => self.names.item(self.scope, namespace, path),
        }
    }

    fn item(&self, name: &syntax::QualifiedName) -> NamedItem {
        self.named(Namespace::Types, &name.segments())
    }

    fn target<'p>(&self, namespace: Namespace, path: &'p syntax::Path) -> PathTarget<'p> {
        let whole = || PathTarget::Item(self.named(namespace, &path.segments()));
        let of = match &path.of {
            None => return whole(),
            Some(syntax::PathOwner::Named(of)) => of,
            Some(syntax::PathOwner::Implementor { ty, implemented }) => {
                return PathTarget::OfImplementor(self.item(&implemented.name), implemented, ty);
            }
        };
        match (self.parameter(&of.name), self.item(&of.name)) {
            (Some(id), _) if of.arguments.is_empty() => PathTarget::OfParameter(id),
            (_, NamedItem::Module(_)) if of.arguments.is_empty() => whole(),
            (_, item) => PathTarget::Inside(item, of),
        }
    }

    fn itself(&self, own: Own<'_>, name: &syntax::QualifiedName) -> Result<Type, Error> {
        let parameters = &self.definitions[own.ty.0].1.generics.parameters;
        match own.arguments.len() == parameters.len() {
            true => Ok(Type::Defined(own.ty, own.arguments.to_vec())),
            false => {
                let construct = "number of type arguments for";
                let line = name.line;
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                Err(Error { line, reason })
            }
        }
    }

    fn parameter(&self, name: &syntax::QualifiedName) -> Option<ParameterId> {
        let of_block = self.scope.block_with(Namespace::Types, &name.to_string());
        if of_block.is_some() {
            return None;
        }
        let mut parameters = self.parameters.iter();
        let found = parameters.position(|parameter| {
            matches!(&parameter.name, ParameterName::Named(other) if name.segments() == [other])
        });
        found.map(ParameterId)
    }

    fn implementor(
        &self,
        of: &syntax::Pattern,
        bounds: &[syntax::Bound],
    ) -> Result<Type<SignatureParameter>, Error> {
        if let Some(function) = generics::function(*self, &bounds.iter().collect())? {
            return Ok(function);
        }
        let line = of.line;
        let unsupported = |construct, name: &str| {
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        };
        let name = of.name();
        let name = name.ok_or_else(|| unsupported("pattern for a parameter of type", "impl"))?;
        let mut parameters = self.parameters.iter();
        let found = parameters.position(|declared| {
            matches!(&declared.name, ParameterName::Implementor { parameter, .. } if parameter == name)
        });
        let found = found.ok_or_else(|| unsupported("`impl` parameter of a trait function", name));
        Ok(Type::Parameter(ParameterId(found?).into()))
    }
}

struct Items<'a> {
    implementors: HashMap<TraitId, Vec<&'a Implementor>>,
    types: Types<'a>,
    declarations: &'a [Declaration<'a>],
    variants: HashMap<(TypeId, &'a str), Variant<'a>>,
    constants: &'a [DeclaredConstant],
    associated_constants: HashMap<(TypeId, &'a str), &'a DeclaredConstant>,
    functions: &'a [DeclaredFunction],
    associated: HashMap<(TypeId, &'a str), Vec<&'a Associated>>,
    conversions: HashMap<TypeId, Vec<&'a Conversion<'a>>>,
    main: Option<FunctionId>,
    traits: &'a [DeclaredTrait<'a>],
    methods: HashMap<(TraitId, &'a str), &'a DeclaredMethod<'a>>,
    sharing: Sharing,
    by_functions: HashSet<(TypeId, TraitId)>,
}

struct Sharing {
    when_cloned: HashSet<TypeId>,
    when_compared: HashSet<TypeId>,
    has_copies_cloned_by_hand: bool,
}

struct Declaration<'a> {
    module: ModuleId,
    rust_name: &'a syntax::Name,
    name: ExportedName,
    parameters: Vec<BoundedParameter>,
    inside: Inside<'a>,
    derives: Vec<LibraryTrait>,
    copying: Copying,
    by_hand: BTreeMap<LibraryTrait, Vec<BoundedParameter>>,
}

#[derive(Clone, Copy, PartialEq)]
enum Copying {
    Whole,
    InParts,
}

impl Declaration<'_> {
    fn has(&self, implemented: LibraryTrait) -> bool {
        self.derives.contains(&implemented) || self.by_hand.contains_key(&implemented)
    }

    fn receiver_position(
        &self,
        arguments: &[Rc<Type>],
        parameters: &[BoundedParameter],
    ) -> Position {
        let named = arguments.iter().zip(&self.parameters);
        let named = named.filter_map(|(argument, declared)| match argument.as_ref() {
            Type::Parameter(id) if parameters[id.0].constraint == declared.constraint => Some(*id),
            _ => None,
        });
        let named: HashSet<ParameterId> = named.collect();
        match self.inside {
            Inside::Struct(_) | Inside::Units(_) if named.len() == arguments.len() => {
                Position::BeforeName
            }
            _ => Position::FirstParameter,
        }
    }

    fn fields(&self) -> Vec<&Field> {
        match &self.inside {
            Inside::Struct(fields) => fields.iter().collect(),
            Inside::Units(_) => Vec::new(),
            Inside::Variants(variants) => {
                variants.iter().flat_map(|(_, _, fields)| fields).collect()
            }
        }
    }
}

enum Inside<'a> {
    Struct(Vec<Field>),
    Units(Units<(&'a syntax::Name, ExportedName), Option<&'a syntax::Expr>>),
    Variants(Vec<(&'a str, ExportedName, Vec<Field>)>),
}

struct Field {
    line: usize,
    rust_name: String,
    is_named: bool,
    stored: StoredField,
    ty: Type,
}

#[derive(Clone, Copy)]
enum Variant<'a> {
    Unit(&'a ExportedName),
    WithFields(&'a ExportedName, &'a [Field]),
}

struct Signature {
    parameters: Vec<Type<SignatureParameter>>,
    result: Option<Type<SignatureParameter>>,
}

struct DeclaredFunction {
    id: FunctionId,
    header: Header,
}

struct Header {
    module: ModuleId,
    name: ExportedName,
    parameters: Vec<BoundedParameter>,
    signature: Signature,
}

#[derive(Clone, Copy)]
enum CalledFunction<'a> {
    Function(&'a DeclaredFunction),
    Associated(&'a Associated),
    OfTrait(&'a DeclaredMethod<'a>),
}

impl<'a> CalledFunction<'a> {
    fn signature(self) -> &'a Signature {
        match self {
            CalledFunction::Function(function) => &function.header.signature,
            CalledFunction::Associated(associated) => &associated.function.header.signature,
            CalledFunction::OfTrait(method) => &method.header.signature,
        }
    }
}

impl Signature {
    fn new(types: Types<'_>, source: &syntax::Signature) -> Result<Self, Error> {
        let parameters = source.parameters.iter();
        let parameters = parameters.map(|parameter| match &parameter.ty {
            syntax::ParameterType::Type(written) => ty(types, written),
            syntax::ParameterType::Implementor(bounds) => {
                types.implementor(&parameter.pattern, bounds)
            }
            syntax::ParameterType::ReferenceToImplementor(bounds) => Ok(Type::Reference(Rc::new(
                types.implementor(&parameter.pattern, bounds)?,
            ))),
        });
        let result = source.result.as_ref();
        let result = result.map(|result| ty(types, result)).transpose()?;
        Ok(Signature {
            parameters: parameters.collect::<Result<_, _>>()?,
            result: result.filter(|ty| *ty != Type::Unit),
        })
    }

    fn generic(
        types: Types<'_>,
        declarations: &[Declaration<'_>],
        generics: &[&syntax::Generics],
        source: &Source<'_>,
    ) -> Result<(Vec<BoundedParameter>, Self), Error> {
        let written = source.signature;
        let (named, functions): (Vec<_>, Vec<_>) = bounds(generics)?
            .into_iter()
            .partition(|(_, bounds)| function_type(bounds).is_none());
        let parameters = generics::parameters(types, named, &written.parameters)?;
        let types = Types {
            parameters: &parameters,
            ..types.at(source.module)
        };
        let functions = functions.into_iter().filter_map(|(name, bounds)| {
            let function = generics::function(types, &bounds).transpose()?;
            Some(function.map(|ty| (name, Rc::new(ty))))
        });
        let functions: Vec<_> = functions.collect::<Result<_, _>>()?;
        let types = Types {
            functions: &functions,
            ..types
        };
        let signature = Signature::new(types, written)?;
        let own = types
            .own
            .map(|Own { ty, arguments }| Type::Defined(ty, arguments.to_vec()));
        let written = signature.parameters.iter().chain(&signature.result);
        let compared = written.map(Type::without_names).chain(own);
        let compared = compared.flat_map(|ty| compared_in(declarations, &ty));
        let compared: HashSet<ParameterId> = compared.collect();
        Ok((raised(parameters, compared), signature))
    }
}

struct Source<'a, Body = syntax::Block> {
    module: ModuleId,
    signature: &'a syntax::Signature,
    body: &'a Body,
}

impl<'a> From<(ModuleId, &'a syntax::Function)> for Source<'a> {
    fn from((module, function): (ModuleId, &'a syntax::Function)) -> Self {
        Source {
            module,
            signature: &function.signature,
            body: &function.body,
        }
    }
}

impl<'a> Source<'a> {
    fn written(&self, values: &'a Values<'a>) -> WrittenItem<'a> {
        WrittenItem {
            scope: self.module.into(),
            values,
            name: &self.signature.name,
            body: Body::Function {
                parameters: &self.signature.parameters,
                block: self.body,
            },
        }
    }
}

impl<'a> Source<'a, Option<syntax::Block>> {
    fn provided(&self) -> Option<Source<'a>> {
        Some(Source {
            module: self.module,
            signature: self.signature,
            body: self.body.as_ref()?,
        })
    }
}

struct WrittenTrait<'a> {
    module: ModuleId,
    source: &'a syntax::Trait,
    methods: Vec<WrittenMethod<'a>>,
}

struct WrittenMethod<'a> {
    source: &'a syntax::AssociatedFunction<Option<syntax::Block>>,
    written: String,
    name: ExportedName,
}

struct DeclaredTrait<'a> {
    module: ModuleId,
    source: &'a syntax::Trait,
    methods: Vec<DeclaredMethod<'a>>,
}

struct DeclaredMethod<'a> {
    source: Source<'a, Option<syntax::Block>>,
    receiver: syntax::Receiver,
    header: Header,
}

impl Items<'_> {
    fn implemented(&self, Held { ty, by }: Held, name: &str) -> Option<&Associated> {
        let functions = self.associated.get(&(ty, name))?.iter();
        let mut functions = functions.copied();
        functions.find(|associated| associated.owner.belonging.implemented() == Some(by))
    }

    fn holder(&self, held: Held) -> Holder {
        let declared = &self.traits[held.by.0];
        let methods = declared.methods.iter().filter_map(|method| {
            let implemented = self.implemented(held, &method.source.signature.name.text)?;
            Some((method.header.name.clone(), implemented.function.id))
        });
        let methods: Vec<(ExportedName, FunctionId)> = methods.collect();
        let is_method = |name: &ExportedName| methods.iter().any(|(method, _)| method == name);
        let inside = format!("as_{}", declared.source.name.text);
        Holder {
            held,
            name: ExportedName::inside(&self.declarations[held.ty.0].rust_name.text, &inside),
            value: ExportedName::from("value").free(&is_method),
            methods,
        }
    }
}

impl DeclaredTrait<'_> {
    fn passing(&self) -> Passing {
        let mut methods = self.methods.iter();
        match methods.any(|method| method.receiver == syntax::Receiver::Changing) {
            true => Passing::Pointer,
            false => Passing::Value,
        }
    }
}

impl From<DeclaredTrait<'_>> for Interface {
    fn from(declared: DeclaredTrait<'_>) -> Self {
        let DeclaredTrait {
            module,
            source,
            methods,
        } = declared;
        let methods = methods.into_iter().map(|method| {
            let Header {
                name, signature, ..
            } = method.header;
            let Signature { parameters, result } = signature;
            InterfaceMethod {
                name,
                parameters: parameters.iter().map(Type::without_names).collect(),
                result: result.as_ref().map(Type::without_names),
            }
        });
        Self {
            module,
            name: ExportedName::from(source.name.text.as_str()),
            methods: methods.collect(),
        }
    }
}

struct Associated {
    owner: Owner,
    function: DeclaredFunction,
    provided: Option<Vec<BoundedParameter>>,
}

impl Associated {
    fn method(&self) -> Option<Method<'_>> {
        Some((self.owner.receiver?, CalledFunction::Associated(self)))
    }
}

type Method<'a> = ((syntax::Receiver, Position), CalledFunction<'a>);

struct WrittenImplementation<'a> {
    module: ModuleId,
    source: &'a syntax::Implementation,
    implemented: Option<Implemented>,
    of: Implementor,
}

#[derive(Clone, Copy)]
enum Implemented {
    Trait(TraitId),
    Library(LibraryTrait),
}

impl Implemented {
    fn new(item: &NamedItem, arguments: &[syntax::Type]) -> Option<Self> {
        match (item, arguments) {
            (NamedItem::Trait(id), []) => Some(Implemented::Trait(*id)),
            (NamedItem::Library(name), []) => {
                let implemented = match name.as_str() {
                    "Clone" => LibraryTrait::Clone,
                    "Copy" => LibraryTrait::Copy,
                    "Default" => LibraryTrait::Default,
                    "Eq" => LibraryTrait::Eq,
                    "PartialEq" => LibraryTrait::PartialEq,
                    _ => return None,
                };
                Some(Implemented::Library(implemented))
            }
            _ => None,
        }
    }
}

struct Conversion<'a> {
    source: Source<'a>,
    from: Type,
    into: TypeId,
    function: DeclaredFunction,
}

enum Belonging {
    Type(ModuleId, syntax::Visibility),
    Trait(TraitId),
    Library(LibraryTrait),
}

impl Belonging {
    fn implemented(&self) -> Option<TraitId> {
        match self {
            Belonging::Type(..) | Belonging::Library(_) => None,
            Belonging::Trait(id) => Some(*id),
        }
    }
}

#[derive(Clone)]
struct Implementor {
    ty: TypeId,
    parameters: Vec<BoundedParameter>,
    arguments: Vec<Rc<Type>>,
}

impl Implementor {
    fn itself(&self) -> Type {
        Type::Defined(self.ty, self.arguments.clone())
    }
}

struct Owner {
    belonging: Belonging,
    of: Implementor,
    receiver: Option<(syntax::Receiver, Position)>,
}

impl Owner {
    fn implementor(&self) -> ParameterId {
        ParameterId(self.of.parameters.len())
    }

    fn of_method(&self) -> Option<TypedMethod> {
        let (_, position) = self.receiver?;
        let arguments = self.of.arguments.iter();
        (position == Position::BeforeName).then(|| TypedMethod {
            of: self.of.ty,
            parameters: arguments.flat_map(|ty| ty.mentioned()).collect(),
            is_of_interface: self.belonging.implemented().is_some(),
        })
    }
}

struct AllItems<'a> {
    constants: Vec<(ModuleId, &'a syntax::Constant)>,
    definitions: Vec<(ModuleId, &'a syntax::Definition)>,
    traits: Vec<(ModuleId, &'a syntax::Trait)>,
    implementations: Vec<(ModuleId, &'a syntax::Implementation)>,
    functions: Vec<(ModuleId, &'a syntax::Function)>,
}

impl<'a> From<&'a Modules> for AllItems<'a> {
    fn from(modules: &'a Modules) -> Self {
        let definitions = modules.items().flat_map(|(id, items)| {
            let definitions = items.definitions.iter();
            definitions.map(move |definition| (id, &definition.item))
        });
        let traits = modules.items().flat_map(|(id, items)| {
            let traits = items.traits.iter();
            traits.map(move |defined| (id, &defined.item))
        });
        let implementations = modules.items().flat_map(|(id, items)| {
            let implementations = items.implementations.iter();
            implementations.map(move |implementation| (id, implementation))
        });
        let functions = modules.items().flat_map(|(id, items)| {
            let functions = items.functions.iter();
            functions.map(move |function| (id, &function.item))
        });
        let constants = modules.items().flat_map(|(id, items)| {
            let constants = items.constants.iter();
            constants.map(move |constant| (id, &constant.item))
        });
        AllItems {
            constants: constants.collect(),
            definitions: definitions.collect(),
            traits: traits.collect(),
            implementations: implementations.collect(),
            functions: functions.collect(),
        }
    }
}

pub(crate) fn resolve(modules: &Modules) -> Result<Program, Error> {
    let known = Names::try_from(modules)?;
    let source = AllItems::from(modules);
    let written = source.definitions.iter();
    let written = written.map(|(_, definition)| &definition.name);
    let written_traits = associated::written(&known, &source)?;
    let types = Types {
        names: &known,
        scope: ModuleId::ROOT.into(),
        definitions: &source.definitions,
        written_traits: &written_traits,
        parameters: &[],
        functions: &[],
        own: None,
    };
    let entry = Entry::find(&known, &source.functions)?;
    let functions = source.functions.iter().zip((0..).map(FreeFunction));
    let exported = functions.filter(|(_, id)| match entry {
        Some(Entry::Itself(main)) => main != *id,
        Some(Entry::Reported(..)) | None => true,
    });
    let written = written.chain(exported.map(|((_, function), _)| &function.signature.name));
    let written = written.chain(source.traits.iter().map(|(_, defined)| &defined.name));
    let written = written.map(|name| (ExportedName::from(name.text.as_str()), name.line));
    let variants = source.definitions.iter().flat_map(|(_, definition)| {
        let variants = variants_of(definition).iter().map(|variant| &variant.name);
        variants.map(|variant| {
            let name = ExportedName::inside(&definition.name.text, &variant.text);
            (name, variant.line)
        })
    });
    let names = written.chain(variants);

    let declarations = source.definitions.iter();
    let declarations = declarations
        .map(|(module, definition)| {
            let types = types.at(*module);
            let derives = definition.derives.iter();
            let derives = derives.map(|written| derived(types, written));
            let derives = derives.collect::<Result<Vec<Vec<LibraryTrait>>, _>>()?;
            let attribute = |sought| derives.iter().position(|derives| derives.contains(&sought));
            let copying = match (
                attribute(LibraryTrait::Copy),
                attribute(LibraryTrait::Clone),
            ) {
                (Some(copy), Some(clone))
                    if copy <= clone && definition.generics.parameters.is_empty() =>
                {
                    Copying::Whole
                }
                _ => Copying::InParts,
            };
            let parameters = generics::parameters(types, bounds(&[&definition.generics])?, &[])?;
            let types = Types {
                parameters: &parameters,
                ..types
            };
            let representation = represented(definition)?;
            let inside = match &definition.content {
                syntax::Content::Struct(written) => Inside::Struct(fields(types, written)?),
                syntax::Content::Enum(written) => {
                    let name = |variant: &syntax::Variant| {
                        ExportedName::inside(&definition.name.text, &variant.name.text)
                    };
                    let variants = written.iter().map(|variant| {
                        let fields = match &variant.form {
                            syntax::VariantForm::Fields(written) => fields(types, written)?,
                            syntax::VariantForm::Discriminant(_) => Vec::new(),
                        };
                        Ok((&variant.name, name(variant), fields))
                    });
                    let variants: Vec<_> = variants.collect::<Result<_, _>>()?;
                    let has_fields = written.iter().any(has_fields);
                    let first_numbered = first_numbered(written);
                    let of = first_numbered.map(|_| Integer::Isize);
                    match (has_fields, representation.or(of), written.as_slice()) {
                        (true, ..) => match first_numbered {
                            None => {
                                let variants = variants.into_iter();
                                let variants = variants.map(|(name, exported, fields)| {
                                    (name.text.as_str(), exported, fields)
                                });
                                Inside::Variants(variants.collect())
                            }
                            Some(variant) => return Err(refused_discriminant(&variant.name)),
                        },
                        (false, Some(of), [first, more @ ..]) => {
                            let more = more.iter().collect();
                            let units = AtLeastOne { first, more };
                            let units = units.map(|variant| {
                                ((&variant.name, name(variant)), discriminant(variant))
                            });
                            Inside::Units(Units::Numbered(of, units))
                        }
                        (false, ..) => {
                            let names = variants.into_iter();
                            let names = names.map(|(rust_name, name, _)| (rust_name, name));
                            Inside::Units(Units::InOrder(names.collect()))
                        }
                    }
                }
            };
            Ok(Declaration {
                module: *module,
                rust_name: &definition.name,
                name: ExportedName::from(definition.name.text.as_str()),
                parameters,
                inside,
                derives: derives.concat(),
                copying,
                by_hand: BTreeMap::new(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let declarations = with_keys(declarations);
    if let Some(passed) = growing(&nested(&declarations)) {
        return Err(grown(passed));
    }
    let direct = cycles(&declarations, contained);
    if let Some(Closing { to, .. }) = direct.iter().min_by_key(|closing| closing.to.0) {
        let name = declarations[to.0].rust_name;
        return Err(Error {
            line: name.line,
            reason: Reason::Meaning {
                construct: "struct that contains itself",
                name: name.text.clone(),
            },
        });
    }
    let boxed = cycles(&declarations, defined).into_iter();
    let boxed: HashSet<(TypeId, usize)> =
        boxed.map(|closing| (closing.of, closing.field)).collect();
    let implementations = associated::implementations(types, &source)?;
    let by_hand = associated::by_hand(&declarations, &implementations)?;
    let declarations = declarations.into_iter().zip(0..);
    let declarations = declarations.map(|(declaration, id)| {
        let inside = match declaration.inside {
            Inside::Struct(fields) => {
                let fields = fields.into_iter().enumerate().map(|(index, field)| {
                    let storage = match boxed.contains(&(TypeId(id), index)) {
                        true => Storage::Boxed,
                        false => Storage::Direct,
                    };
                    let name = field.stored.name;
                    Field {
                        stored: StoredField { name, storage },
                        ..field
                    }
                });
                Inside::Struct(fields.collect())
            }
            inside => inside,
        };
        Declaration {
            inside,
            by_hand: by_hand.get(&TypeId(id)).cloned().unwrap_or_default(),
            ..declaration
        }
    });
    let declarations: Vec<Declaration<'_>> = declarations.collect();
    let has_copies_cloned_by_hand = declarations.iter().any(|declaration| {
        declaration.by_hand.contains_key(&LibraryTrait::Clone)
            && declaration.has(LibraryTrait::Copy)
    });
    let sharing = Sharing {
        when_cloned: sharing(&declarations, Derived::Clone),
        when_compared: sharing(&declarations, Derived::Equality),
        has_copies_cloned_by_hand,
    };
    let traits = associated::traits(types)?;
    let associated_functions =
        associated::functions(types, &declarations, &traits, &implementations)?;
    let by_functions = associated_functions.iter().filter_map(|(_, associated)| {
        let Associated { owner, .. } = associated;
        match owner.receiver? {
            (_, Position::FirstParameter) => Some((owner.of.ty, owner.belonging.implemented()?)),
            (_, Position::BeforeName) => None,
        }
    });
    let by_functions: HashSet<(TypeId, TraitId)> = by_functions.collect();
    let mut fields = declarations.iter().flat_map(|declaration| {
        let fields = declaration.fields().into_iter();
        fields.map(move |field| (declaration, field))
    });
    let misfit = fields.find_map(|(declaration, field)| {
        let context = Context {
            declarations: &declarations,
            sharing: &sharing,
            by_functions: &by_functions,
            parameters: &declaration.parameters,
        };
        Some(context.misfit_inside(&field.ty)?.at(field.line))
    });
    if let Some(misfit) = misfit {
        return Err(misfit);
    }
    let variants = declarations.iter().zip(0..).flat_map(|(declaration, id)| {
        let variants: Vec<(&str, Variant<'_>)> = match &declaration.inside {
            Inside::Struct(_) => Vec::new(),
            Inside::Units(units) => {
                let units = units.names().into_iter();
                units
                    .map(|(written, name)| (written.text.as_str(), Variant::Unit(name)))
                    .collect()
            }
            Inside::Variants(variants) => {
                let variants = variants.iter();
                variants
                    .map(|(rust_name, name, fields)| {
                        (*rust_name, Variant::WithFields(name, fields))
                    })
                    .collect()
            }
        };
        let variants = variants.into_iter();
        variants.map(move |(rust_name, variant)| ((TypeId(id), rust_name), variant))
    });
    let variants = variants.collect();

    let first = FunctionId(associated_functions.len());
    let conversions = associated::conversions(types, &declarations, first, &source)?;
    let names = names.map(|(name, line)| ((None, name), line));
    let fields = declarations.iter().zip(0..).flat_map(|(declaration, id)| {
        let fields = match &declaration.inside {
            Inside::Struct(fields) => &fields[..],
            Inside::Units(_) | Inside::Variants(_) => &[],
        };
        let fields = fields.iter();
        fields.map(move |field| ((Some(TypeId(id)), field.stored.name.clone()), field.line))
    });
    let converting = conversions.iter().map(|conversion| {
        let name = conversion.function.header.name.clone();
        ((None, name), conversion.source.signature.name.line)
    });
    let functions = associated_functions.iter().map(|(source, associated)| {
        let Associated {
            owner, function, ..
        } = associated;
        let of = match owner.receiver {
            Some((_, Position::BeforeName)) => Some(owner.of.ty),
            Some((_, Position::FirstParameter)) | None => None,
        };
        let name = function.header.name.clone();
        ((of, name), source.signature.name.line)
    });
    let names = names.chain(fields).chain(functions).chain(converting);
    let names: Vec<((Option<TypeId>, ExportedName), usize)> = names.collect();

    let ids = (associated_functions.len() + conversions.len()..).map(FunctionId);
    let declared = source.functions.iter().zip(ids);
    let declared = declared
        .map(|(&(module, function), id)| {
            let types = types.at(module);
            let source = Source::from((module, function));
            let name = ExportedName::from(source.signature.name.text.as_str());
            let generics = [&source.signature.generics];
            let (parameters, signature) =
                Signature::generic(types, &declarations, &generics, &source)?;
            let header = Header {
                module,
                name,
                parameters,
                signature,
            };
            Ok(DeclaredFunction { id, header })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let reporter = match entry {
        Some(Entry::Reported(FreeFunction(main), written)) => {
            let result = declared[main].header.signature.result.as_ref();
            Some(entry::reporter(written, result)?)
        }
        Some(Entry::Itself(_)) | None => None,
    };

    let methods = traits
        .iter()
        .zip((0..).map(TraitId))
        .flat_map(|(declared, id)| {
            let methods = declared.methods.iter();
            methods.map(move |method| ((id, method.source.signature.name.text.as_str()), method))
        });
    let by_result = conversions.iter();
    let by_result = by_result.map(|conversion| (conversion.into, conversion));
    let by_name = associated_functions.iter().map(|(source, associated)| {
        let name = source.signature.name.text.as_str();
        ((associated.owner.of.ty, name), associated)
    });
    let implementors = implementations.iter();
    let implementors = implementors.filter_map(
        |WrittenImplementation {
             implemented, of, ..
         }| match implemented {
            Some(Implemented::Trait(id)) => Some((*id, of)),
            Some(Implemented::Library(_)) | None => None,
        },
    );
    let of_modules = source.constants.iter();
    let of_modules = of_modules.map(|&(module, source)| WrittenConstant {
        module,
        own: None,
        source,
    });
    let of_types = implementations.iter().flat_map(WrittenConstant::of_type);
    let written_constants: Vec<WrittenConstant<'_>> = of_modules.chain(of_types).collect();
    let constants = written_constants
        .iter()
        .map(|written| written.declared(types));
    let constants: Vec<DeclaredConstant> = constants.collect::<Result<_, _>>()?;
    let associated_constants = written_constants.iter().zip(&constants);
    let associated_constants = associated_constants.filter_map(|(written, declared)| {
        let of = written.own?.ty;
        Some(((of, written.source.name.text.as_str()), declared))
    });
    let items = Items {
        types,
        constants: &constants,
        associated_constants: associated_constants.collect(),
        implementors: grouped(implementors),
        conversions: grouped(by_result),
        main: match entry {
            Some(Entry::Itself(FreeFunction(main))) => Some(declared[main].id),
            Some(Entry::Reported(..)) | None => None,
        },
        traits: &traits,
        methods: methods.collect(),
        declarations: &declarations,
        variants,
        functions: &declared,
        associated: grouped(by_name),
        sharing,
        by_functions,
    };
    let unknown = Values::default();
    let initialized = written_constants.iter().zip(&constants);
    let initialized = initialized.map(|(written, declared)| {
        let itself = written.own.map_or(Itself::Nothing, Itself::Type);
        let syntax::Constant { name, value, .. } = written.source;
        let body = WrittenItem {
            scope: written.module.into(),
            values: &unknown,
            name,
            body: Body::Value(value),
        };
        declared.initialized(&items, itself, body)
    });
    let initialized: Vec<Initialized> = initialized.collect::<Result<_, _>>()?;
    let discriminants = declarations.iter().map(|declaration| {
        let Inside::Units(units) = &declaration.inside else {
            return Ok(Vec::new());
        };
        constants::discriminants(&items, declaration.module, units)
    });
    let discriminants: Vec<Vec<Discriminant<'_>>> = discriminants.collect::<Result<_, _>>()?;
    let initializers = initialized.iter().map(|Initialized { initializer, .. }| {
        (&initializer.name, Initializer::Written(initializer))
    });
    let numbers = discriminants.iter().flatten();
    let numbers =
        numbers.map(|discriminant| (discriminant.name, discriminant.initializer.as_ref()));
    let values = Values::of(&unknown, initializers.chain(numbers).collect());
    let functions = source.functions.iter().zip(&declared);
    let functions = functions.map(|(function, declared)| {
        let source = Source::from(*function);
        inference::function(
            &items,
            Itself::Nothing,
            &declared.header,
            source.written(&values),
        )
    });
    let reporting = reporter.iter().map(|(header, function)| {
        let source = Source::from((ModuleId::ROOT, function));
        inference::function(&items, Itself::Nothing, header, source.written(&values))
    });
    let converting = conversions.iter().map(|conversion| {
        let itself = Itself::Type(Own {
            ty: conversion.into,
            arguments: &[],
        });
        let header = &conversion.function.header;
        inference::function(&items, itself, header, conversion.source.written(&values))
    });
    let associated = associated_functions.iter().map(|(source, associated)| {
        let Associated {
            owner,
            function,
            provided,
        } = associated;
        let itself = match provided {
            None => Itself::Owner(owner),
            Some(parameters) => Itself::Provided { owner, parameters },
        };
        inference::function(&items, itself, &function.header, source.written(&values))
    });
    let methods = traits.iter().flat_map(|declared| &declared.methods);
    let provided = methods.filter_map(|method| Some((method, method.source.provided()?)));
    for (method, source) in provided {
        let itself = Itself::Implementor(method.receiver);
        inference::function(&items, itself, &method.header, source.written(&values))?;
    }
    let written_by_hand = associated_functions.iter().filter_map(|(_, associated)| {
        let Owner {
            belonging: Belonging::Library(library),
            of,
            receiver: Some((_, position)),
        } = &associated.owner
        else {
            return None;
        };
        let by_hand = ByHand {
            derived: library.derived()?,
            function: associated.function.id,
            position: *position,
            parameters: of.arguments.iter().flat_map(|ty| ty.mentioned()).collect(),
        };
        Some((of.ty, by_hand))
    });
    let written_by_hand = grouped(written_by_hand);
    let functions = associated
        .chain(converting)
        .chain(functions)
        .chain(reporting);
    let resolved = functions.collect::<Result<Vec<_>, _>>()?;
    let main = match reporter {
        Some(_) => Some(FunctionId(resolved.len() - 1)),
        None => items.main,
    };
    let of_constants = initialized.iter().flat_map(|constant| &constant.held);
    let held = resolved.iter().flat_map(|resolved| &resolved.held);
    let held = of_constants.chain(held);
    let held: BTreeMap<Held, usize> = held.rev().copied().collect();
    let held = held
        .into_iter()
        .map(|(held, line)| (items.holder(held), line));
    let (holders, lines): (Vec<Holder>, Vec<usize>) = held.unzip();
    let resolved = resolved.into_iter().map(|mut resolved| {
        let constants = std::mem::take(&mut resolved.constants);
        let uses = std::mem::take(&mut resolved.uses);
        (resolved, (constants, uses))
    });
    let (resolved, inside): (Vec<_>, Vec<_>) = resolved.unzip();
    let (of_functions, functions_use): (Vec<_>, Vec<_>) = inside.into_iter().unzip();
    let of_functions = of_functions.into_iter().flatten();
    let constants = initialized.into_iter();
    let constants = constants.flat_map(|constant| constant.with(&values));
    let constants: Vec<(NamedConstant, usize)> = constants.chain(of_functions).collect();
    let functions = with_functions(&declarations, resolved)?;
    let associated = associated_functions
        .iter()
        .map(|(_, associated)| associated);
    let types_use = Uses::of_types(&declarations, &associated.collect::<Vec<_>>());
    let Items {
        sharing,
        by_functions,
        ..
    } = items;
    let methods = declarations.iter().zip(0..).map(|(declaration, id)| {
        let context = Context {
            declarations: &declarations,
            sharing: &sharing,
            by_functions: &by_functions,
            parameters: &declaration.parameters,
        };
        let needed = |derived, always: &HashSet<TypeId>| {
            let fields = declaration.fields().into_iter();
            let used = fields.flat_map(|field| context.with_functions(derived, &field.ty));
            let functions: BTreeSet<ParameterId> = used.collect();
            match always.contains(&TypeId(id)) {
                true => Some(Needed::Always(functions)),
                false => Some(Needed::WithFunctions {
                    first: functions.first().copied()?,
                    more: functions.into_iter().skip(1).collect(),
                }),
            }
        };
        let methods = declaration.derives.iter();
        let methods = methods.filter_map(|written| match written {
            LibraryTrait::Clone => {
                needed(Derived::Clone, &sharing.when_cloned).map(DerivedMethod::Clone)
            }
            LibraryTrait::PartialEq => {
                needed(Derived::Equality, &sharing.when_compared).map(DerivedMethod::Equality)
            }
            LibraryTrait::Calculated
            | LibraryTrait::Copy
            | LibraryTrait::Debug
            | LibraryTrait::Default
            | LibraryTrait::Eq
            | LibraryTrait::Hash
            | LibraryTrait::Ord
            | LibraryTrait::PartialOrd
            | LibraryTrait::Send
            | LibraryTrait::Sized
            | LibraryTrait::Sync => None,
        });
        methods.collect::<Vec<_>>()
    });
    let methods: Vec<Vec<DerivedMethod>> = methods.collect();
    let definitions = declarations.into_iter().zip(methods).zip((0..).map(TypeId));
    let definitions = definitions.map(|((declaration, methods), id)| {
        let has_text = declaration.derives.contains(&LibraryTrait::Debug);
        let debugged = has_text.then(|| debugged(&declaration));
        let fields = |fields: Vec<Field>| {
            let fields = fields.into_iter();
            fields.map(|field| (field.stored.name, field.ty)).collect()
        };
        let content = match declaration.inside {
            Inside::Struct(fields) => {
                let fields = fields.into_iter();
                let fields = fields.map(|field| (field.stored, field.ty)).collect();
                Content::Struct { fields, methods }
            }
            Inside::Units(units) => {
                let units = units.numbered(|(written, name)| {
                    let number = values.get(name).and_then(Constant::number);
                    number.ok_or_else(|| refused_discriminant(written))
                })?;
                Content::Units(units.map(|(_, name)| name))
            }
            Inside::Variants(variants) => {
                let variants = variants.into_iter();
                let variants = variants.map(|(_, name, inside)| (name, fields(inside)));
                let variants = variants.collect();
                Content::Variants { variants, methods }
            }
        };
        let parameters = declaration.parameters.iter();
        Ok(Definition {
            module: declaration.module,
            name: declaration.name,
            type_parameters: parameters.map(TypeParameter::from).collect(),
            content,
            debugged,
            by_hand: written_by_hand.get(&id).cloned().unwrap_or_default(),
        })
    });
    let holding = holders.iter().zip(lines);
    let holding = holding.map(|(holder, line)| ((None, holder.name.clone()), line));
    let constants_use = Uses::of_constants(&constants);
    let of_constants = constants.iter();
    let of_constants =
        of_constants.map(|(constant, line)| ((None, constant.initializer.name.clone()), *line));
    let names = names.into_iter().chain(holding).chain(of_constants);
    let names: Vec<_> = names.collect();
    let program = Program {
        main,
        definitions: definitions.collect::<Result<_, _>>()?,
        traits: traits.into_iter().map(Interface::from).collect(),
        constants: constants
            .into_iter()
            .map(|(constant, _)| constant)
            .collect(),
        functions,
        holders,
    };
    let uses = AllUses {
        definitions: &program.definitions,
        types: types_use,
        functions: functions_use,
        constants: constants_use,
    };
    if let Some(refused) = uses.refused() {
        return Err(refused);
    }
    let reserved = program.library().into_iter();
    let reserved: Vec<ExportedName> = reserved.flat_map(LibraryType::names).collect();
    let is_reserved = |((of, name), _): &&((Option<TypeId>, ExportedName), usize)| {
        of.is_none() && reserved.contains(name)
    };
    let item = "second item named in Go";
    if let Some(((_, name), line)) = names.iter().find(is_reserved) {
        let name = name.to_string();
        let construct = item;
        return Err(Error {
            line: *line,
            reason: Reason::Meaning { construct, name },
        });
    }
    match repeated(names) {
        Some(repeated) => {
            let construct = match repeated.name.0 {
                None => item,
                Some(_) => "second field or method named in Go",
            };
            let name = repeated.name.1.to_string();
            Err(repeated.clash(construct, name))
        }
        None => Ok(program),
    }
}

fn debugged(declaration: &Declaration<'_>) -> Debugged {
    let written = |name: &str, fields: &[Field]| {
        let fields = fields.iter();
        let parts = fields.clone();
        let parts = parts.map(|field| (field.stored.clone(), field.ty.clone()));
        let is_named = fields.clone().all(|field| field.is_named);
        let fields = match is_named {
            true => {
                let names = fields.map(|field| field.rust_name.clone());
                let fields = names
                    .zip(parts)
                    .map(|(name, (stored, ty))| (name, stored, ty));
                WrittenFields::Named(fields.collect())
            }
            false => WrittenFields::Unnamed(parts.collect()),
        };
        let name = name.to_string();
        Written { name, fields }
    };
    match &declaration.inside {
        Inside::Struct(fields) => Debugged::Struct(written(&declaration.rust_name.text, fields)),
        Inside::Units(units) => {
            let units = units.names().into_iter();
            Debugged::Units(
                units
                    .map(|(name, unit)| (unit.clone(), name.text.clone()))
                    .collect(),
            )
        }
        Inside::Variants(variants) => {
            let variants = variants.iter();
            let variants =
                variants.map(|(name, variant, fields)| (variant.clone(), written(name, fields)));
            Debugged::Variants(variants.collect())
        }
    }
}

fn discriminant(variant: &syntax::Variant) -> Option<&syntax::Expr> {
    match &variant.form {
        syntax::VariantForm::Fields(_) => None,
        syntax::VariantForm::Discriminant(written) => Some(written),
    }
}

fn first_numbered(variants: &[syntax::Variant]) -> Option<&syntax::Variant> {
    let mut variants = variants.iter();
    variants.find(|variant| discriminant(variant).is_some())
}

fn refused_discriminant(variant: &syntax::Name) -> Error {
    let construct = "discriminant of";
    let name = variant.text.clone();
    let reason = Reason::Meaning { construct, name };
    let line = variant.line;
    Error { line, reason }
}

fn represented(definition: &syntax::Definition) -> Result<Option<Integer>, Error> {
    let mut hints = definition.representation.iter();
    let first = hints.next();
    let known = first.and_then(|hint| integer(&hint.text));
    let refused = match (known, &definition.content) {
        (Some(_), syntax::Content::Enum(variants)) if !variants.iter().any(has_fields) => {
            hints.next()
        }
        _ => first,
    };
    match refused {
        None => Ok(known),
        Some(hint) => {
            let construct = "representation";
            let name = hint.text.clone();
            let reason = Reason::Meaning { construct, name };
            let line = hint.line;
            Err(Error { line, reason })
        }
    }
}

fn has_fields(variant: &syntax::Variant) -> bool {
    match &variant.form {
        syntax::VariantForm::Fields(syntax::Fields::Tuple(fields)) => !fields.is_empty(),
        syntax::VariantForm::Fields(syntax::Fields::Named(fields)) => !fields.is_empty(),
        syntax::VariantForm::Fields(syntax::Fields::Unit)
        | syntax::VariantForm::Discriminant(_) => false,
    }
}

fn variants_of(definition: &syntax::Definition) -> &[syntax::Variant] {
    match &definition.content {
        syntax::Content::Struct(_) => &[],
        syntax::Content::Enum(variants) => variants,
    }
}

fn fields(
    types: Types<'_>,
    written: &syntax::Fields<syntax::Type, syntax::Field>,
) -> Result<Vec<Field>, Error> {
    match written {
        syntax::Fields::Unit => Ok(Vec::new()),
        syntax::Fields::Tuple(written) => positional(types, written),
        syntax::Fields::Named(written) => named(types, written),
    }
}

fn named(types: Types<'_>, written: &[syntax::Field]) -> Result<Vec<Field>, Error> {
    let names = written.iter().map(|field| &field.name);
    let names = names.map(|name| (ExportedName::from(name.text.as_str()), name.line));
    if let Some(repeated) = repeated(names) {
        let name = repeated.name.to_string();
        return Err(repeated.clash("second field named in Go", name));
    }
    let fields = written.iter().map(|field| {
        Ok(Field {
            line: field.ty.line(),
            rust_name: field.name.text.clone(),
            is_named: true,
            stored: StoredField {
                name: ExportedName::from(field.name.text.as_str()),
                storage: Storage::Direct,
            },
            ty: without_mutable((field.ty.line(), &field.name.text), ty(types, &field.ty)?)?,
        })
    });
    fields.collect()
}

fn positional(types: Types<'_>, written: &[syntax::Type]) -> Result<Vec<Field>, Error> {
    let fields = written.iter().enumerate().map(|(position, written)| {
        Ok(Field {
            line: written.line(),
            rust_name: position.to_string(),
            is_named: false,
            stored: StoredField {
                name: ExportedName::unnamed(position),
                storage: Storage::Direct,
            },
            ty: without_mutable((written.line(), &position.to_string()), ty(types, written)?)?,
        })
    });
    fields.collect()
}

struct Repeated<Name> {
    name: Name,
    first: usize,
    second: usize,
}

impl<Name> Repeated<Name> {
    fn clash(&self, construct: &'static str, name: String) -> Error {
        let Repeated { first, second, .. } = *self;
        Error {
            line: second,
            reason: Reason::Clash {
                construct,
                name,
                first,
            },
        }
    }
}

fn repeated<Name: Eq + Hash>(
    names: impl IntoIterator<Item = (Name, usize)>,
) -> Option<Repeated<Name>> {
    let mut names = names.into_iter();
    let taken = names.try_fold(HashMap::new(), |mut taken, (name, line)| {
        match taken.get(&name).copied() {
            None => {
                taken.insert(name, line);
                Ok(taken)
            }
            Some(other) => Err(Repeated {
                name,
                first: line.min(other),
                second: line.max(other),
            }),
        }
    });
    taken.err()
}

fn derived(
    types: Types<'_>,
    derives: &[syntax::QualifiedName],
) -> Result<Vec<LibraryTrait>, Error> {
    let known = derives.iter().map(|derive| {
        let known = match types.named(Namespace::Macros, &derive.segments()) {
            NamedItem::Library(name) => LibraryTrait::new(&name),
            _ => None,
        };
        known.ok_or_else(|| Error {
            line: derive.line,
            reason: Reason::Meaning {
                construct: "derive of",
                name: derive.to_string(),
            },
        })
    });
    known.collect()
}

impl From<&BoundedParameter> for TypeParameter {
    fn from(parameter: &BoundedParameter) -> Self {
        TypeParameter {
            name: parameter.name.clone(),
            constraint: parameter.constraint.clone(),
        }
    }
}

fn with_keys<'a>(declarations: Vec<Declaration<'a>>) -> Vec<Declaration<'a>> {
    let keys = declarations.iter().zip((0..).map(TypeId));
    let keys = keys.flat_map(|(declaration, id)| {
        let written = declaration.parameters.iter().zip((0..).map(ParameterId));
        let written = written.filter(|(parameter, _)| parameter.constraint.ability > Ability::Any);
        let written = written.map(move |(_, parameter)| (Keyed::Map, Keyed::By(id, parameter)));
        let fields = declaration.fields().into_iter();
        let inside = fields.flat_map(|field| in_keys(&field.ty));
        let inside = inside.map(move |(keyed, parameter)| (keyed, Keyed::By(id, parameter)));
        written.chain(inside).collect::<Vec<_>>()
    });
    let keyed = spread(&grouped(keys), HashSet::new(), Keyed::Map);
    let declarations = declarations.into_iter().zip((0..).map(TypeId));
    let declarations = declarations.map(|(declaration, id)| {
        let parameters = (0..declaration.parameters.len()).map(ParameterId);
        let compared = parameters.filter(|parameter| keyed.contains(&Keyed::By(id, *parameter)));
        Declaration {
            parameters: raised(declaration.parameters, compared),
            ..declaration
        }
    });
    declarations.collect()
}

fn nested(declarations: &[Declaration<'_>]) -> Vec<Passed> {
    let passed = declarations.iter().zip((0..).map(TypeId));
    let passed = passed.flat_map(|(declaration, id)| {
        let fields = declaration.fields().into_iter();
        fields.flat_map(move |field| {
            let mentions = mentions(&field.ty).into_iter();
            mentions.flat_map(move |(to, of, ty)| {
                let mentioned = ty.mentioned().into_iter();
                mentioned.map(move |parameter| Passed {
                    line: field.line,
                    name: declaration.parameters[parameter.0]
                        .name
                        .written()
                        .to_string(),
                    from: Node(Of::Type(id), parameter),
                    to: Node(Of::Type(to), of),
                    is_inside: !matches!(ty, Type::Parameter(_)),
                })
            })
        })
    });
    passed.collect()
}

fn grown(Passed { line, name, .. }: &Passed) -> Error {
    Error {
        line: *line,
        reason: Reason::Meaning {
            construct: "type argument that grows for",
            name: name.clone(),
        },
    }
}

fn with_functions(
    declarations: &[Declaration<'_>],
    resolved: Vec<Resolved<'_, impl FnOnce(PassedFunctions) -> Function>>,
) -> Result<Vec<Function>, Error> {
    let node = |Node(of, parameter)| match of {
        Of::Type(_) => Node(of, parameter),
        Of::Function(id) => resolved[id.0].node(id, parameter),
    };
    let ids = || (0..).map(FunctionId);
    let passed = resolved.iter().zip(ids()).flat_map(|(resolved, id)| {
        let mentioned = resolved.mentioned.iter();
        mentioned.map(move |mentioned| Passed {
            line: mentioned.line,
            name: resolved.parameters[mentioned.parameter.0]
                .name
                .written()
                .to_string(),
            from: resolved.node(id, mentioned.parameter),
            to: node(mentioned.by),
            is_inside: mentioned.is_inside,
        })
    });
    let passed: Vec<Passed> = nested(declarations).into_iter().chain(passed).collect();
    if let Some(passed) = growing(&passed) {
        return Err(grown(passed));
    }
    let callers = resolved.iter().zip(ids()).flat_map(|(resolved, id)| {
        let mentioned = resolved.mentioned.iter();
        mentioned.flat_map(move |mentioned| {
            let from = Node(Of::Function(id), mentioned.parameter);
            let derived = mentioned.with_functions.iter();
            derived.map(move |derived| ((mentioned.by, *derived), (from, *derived)))
        })
    });
    let callers = grouped(callers);
    let needed = resolved.iter().zip(ids()).flat_map(|(resolved, id)| {
        let of = Of::Function(id);
        let needed = resolved.needed.iter();
        needed.map(move |(parameter, derived)| (Node(of, *parameter), *derived))
    });
    let known = needed.fold(HashSet::new(), |known, need| spread(&callers, known, need));
    let functions = resolved.into_iter().zip(ids()).map(|(resolved, id)| {
        let of = Of::Function(id);
        let parameters = (0..resolved.parameters.len()).map(ParameterId);
        let functions = parameters.flat_map(|parameter| {
            let derived = [Derived::Clone, Derived::Equality, Derived::Debug].into_iter();
            derived.map(move |derived| (parameter, derived))
        });
        let functions = functions
            .filter(|(parameter, derived)| known.contains(&(Node(of, *parameter), *derived)));
        let functions: PassedFunctions = functions.collect();
        let is_of_interface = resolved.method.is_some_and(|method| method.is_of_interface);
        let other = functions.iter().find(|(_, derived)| {
            is_of_interface || resolved.by_hand.is_some_and(|by_hand| by_hand != *derived)
        });
        match other {
            Some((parameter, derived)) => {
                let name = resolved.parameters[parameter.0].name.written().to_string();
                let construct = match derived {
                    Derived::Clone => "clone in a trait function of",
                    Derived::Equality => "equality in a trait function of",
                    Derived::Debug => "Debug text in a trait function of",
                };
                let reason = Reason::Meaning { construct, name };
                let line = resolved.line;
                Err(Error { line, reason })
            }
            None => Ok((resolved.build)(functions)),
        }
    });
    functions.collect()
}

fn sharing(declarations: &[Declaration<'_>], derived: Derived) -> HashSet<TypeId> {
    let ids = (0..).map(TypeId);
    let needs = declarations.iter().zip(ids).flat_map(|(declaration, id)| {
        if declaration.by_hand.contains_key(&derived.into()) {
            return vec![(Need::Storage, Need::Definition(id))];
        }
        if derived == Derived::Clone && declaration.copying == Copying::Whole {
            return Vec::new();
        }
        let fields = declaration.fields().into_iter();
        let needs = fields.flat_map(|field| field.ty.needs(derived));
        needs
            .map(move |need| (need, Need::Definition(id)))
            .collect::<Vec<_>>()
    });
    let known = spread(&grouped(needs), HashSet::new(), Need::Storage).into_iter();
    let known = known.filter_map(|need| match need {
        Need::Storage => None,
        Need::Definition(id) => Some(id),
    });
    known.collect()
}

struct Closing {
    of: TypeId,
    field: usize,
    to: TypeId,
}

type ClosingWhenLeft = HashMap<TypeId, Option<Vec<Closing>>>;

fn cycles(
    declarations: &[Declaration<'_>],
    contained: impl Fn(&Type) -> Vec<TypeId>,
) -> Vec<Closing> {
    let ids = (0..declarations.len()).map(TypeId);
    let known = ids.fold(HashMap::new(), |known, id| {
        walked(declarations, &contained, known, id)
    });
    known.into_values().flatten().flatten().collect()
}

fn walked(
    declarations: &[Declaration<'_>],
    contained: &impl Fn(&Type) -> Vec<TypeId>,
    mut known: ClosingWhenLeft,
    id: TypeId,
) -> ClosingWhenLeft {
    let Inside::Struct(fields) = &declarations[id.0].inside else {
        return known;
    };
    if known.contains_key(&id) {
        return known;
    }
    known.insert(id, None);
    let edges = fields.iter().enumerate().flat_map(|(field, declared)| {
        let types = contained(&declared.ty).into_iter();
        types.map(move |to| Closing { of: id, field, to })
    });
    let edges: Vec<Closing> = edges.collect();
    let types = edges.iter().map(|edge| edge.to);
    let mut known = types.fold(known, |known, to| {
        walked(declarations, contained, known, to)
    });
    let closing = edges.into_iter();
    let closing = closing.filter(|edge| matches!(known.get(&edge.to), Some(None)));
    let closing = closing.collect();
    known.insert(id, Some(closing));
    known
}

fn defined(ty: &Type) -> Vec<TypeId> {
    match ty {
        Type::Defined(id, arguments) => {
            let inside = arguments.iter().flat_map(|ty| defined(ty));
            std::iter::once(*id).chain(inside).collect()
        }
        Type::Reference(inside) | Type::Option(inside) => defined(inside),
        Type::Result(value, error) => {
            let types = [value, error].into_iter();
            types.flat_map(|ty| defined(ty)).collect()
        }
        Type::Tuple(parts) => parts.iter().flat_map(|ty| defined(ty)).collect(),
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::ParseError(_)
        | Type::IntErrorKind
        | Type::Str
        | Type::String
        | Type::Object(_)
        | Type::Parameter(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Unit
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::HashSet(_)
        | Type::Function { .. }
        | Type::Iterator(..)
        | Type::Range(..) => Vec::new(),
    }
}

fn contained(ty: &Type) -> Vec<TypeId> {
    match ty {
        Type::Defined(id, _) => vec![*id],
        Type::Tuple(parts) => parts.iter().flat_map(|ty| contained(ty)).collect(),
        Type::Reference(to) => contained(to),
        Type::Bool
        | Type::Integer(_)
        | Type::Float(_)
        | Type::Char
        | Type::ExitCode
        | Type::ParseError(_)
        | Type::IntErrorKind
        | Type::Str
        | Type::String
        | Type::Object(_)
        | Type::Parameter(_)
        | Type::MutableReference(_)
        | Type::Box(_)
        | Type::Unit
        | Type::Option(_)
        | Type::Result(..)
        | Type::Vec(_)
        | Type::Slice(_)
        | Type::HashMap(..)
        | Type::HashSet(_)
        | Type::Function { .. }
        | Type::Iterator(..)
        | Type::Range(..) => Vec::new(),
    }
}

fn ty<P: Parameter>(types: Types<'_>, written: &syntax::Type) -> Result<Type<P>, Error> {
    let unsupported = |construct, name: &syntax::QualifiedName| {
        let line = name.line;
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    };
    let object = |syntax::Object { of, more }: &syntax::Object| {
        let name = &of.name;
        if !more.is_empty() {
            let traits = std::iter::once(of).chain(more);
            let traits: Vec<String> = traits.map(|of| of.name.to_string()).collect();
            let construct = "dyn of several traits";
            let (line, name) = (name.line, traits.join(" + "));
            let reason = Reason::Meaning { construct, name };
            return Err(Error { line, reason });
        }
        if !of.arguments.is_empty() {
            return Err(unsupported("dyn of the generic trait", name));
        }
        match types.item(name) {
            NamedItem::Trait(id) => Ok(Type::Object(id)),
            _ => Err(unsupported("dyn of", name)),
        }
    };
    let too_large = "size of the type inside";
    let inside = |(line, name): (usize, String), inside: Type<P>| {
        let inside = without_mutable((line, &name), inside)?;
        P::inside(inside).map_err(|TooManyParts| {
            let construct = too_large;
            let reason = Reason::Meaning { construct, name };
            Error { line, reason }
        })
    };
    let tuple = |line, parts: &AtLeastOne<syntax::Type>| {
        let name = written_tuple(parts.iter().count());
        let parts = parts.borrowed();
        let parts = parts.map(|part| inside((line, name.clone()), ty(types, part)?));
        Ok(Type::Tuple(parts.transposed()?))
    };
    let omitted = |line| P::omitted(line).map(Type::Parameter);
    match written {
        syntax::Type::Value(named) => {
            let found = value_type(types, &named.name, &named.arguments)?;
            found.ok_or_else(|| unsupported("type", &named.name))
        }
        syntax::Type::Reference(named) => match value_type(types, &named.name, &named.arguments)? {
            None if named.name.segments() == ["str"] && named.arguments.is_empty() => {
                Ok(Type::Reference(Rc::new(Type::Str)))
            }
            None => Err(unsupported("reference to", &named.name)),
            Some(to) => {
                let to = P::inside(to);
                let to = to.map_err(|TooManyParts| unsupported(too_large, &named.name));
                Ok(Type::Reference(to?))
            }
        },
        syntax::Type::Slice { line, element } => {
            let element = ty(types, element)?;
            let element = inside((*line, "&[_]".to_string()), element)?;
            Ok(Type::Reference(Rc::new(Type::Slice(element))))
        }
        syntax::Type::MutableReferenceToSlice { line, element } => {
            let element = ty(types, element)?;
            let element = inside((*line, "&mut [_]".to_string()), element)?;
            Ok(Type::MutableReference(Rc::new(Type::Slice(element))))
        }
        syntax::Type::Object(written) => object(written),
        syntax::Type::ReferenceToObject(written) => Ok(Type::Reference(Rc::new(object(written)?))),
        syntax::Type::Unit { .. } => Ok(Type::Unit),
        syntax::Type::ReferenceToUnit { .. } => Ok(Type::Reference(Rc::new(Type::Unit))),
        syntax::Type::Tuple { line, parts } => tuple(*line, parts),
        syntax::Type::ReferenceToTuple { line, parts } => {
            let to = inside((*line, "&".to_string()), tuple(*line, parts)?)?;
            Ok(Type::Reference(to))
        }
        syntax::Type::MutableReference { line, to } => {
            let refused = |name: &str| {
                let construct = "mutable reference to";
                let name = name.to_string();
                let reason = Reason::Meaning { construct, name };
                let line = *line;
                Err(Error { line, reason })
            };
            let to = match &**to {
                syntax::Type::Value(named)
                    if named.name.segments() == ["str"] && named.arguments.is_empty() =>
                {
                    return refused("str");
                }
                syntax::Type::Object(_) => return refused("dyn"),
                to => ty(types, to)?,
            };
            let to = inside((*line, "&mut".to_string()), to)?;
            Ok(Type::MutableReference(to))
        }
        syntax::Type::Omitted { line } => omitted(*line),
        syntax::Type::ReferenceToOmitted { line } => Ok(Type::Reference(Rc::new(omitted(*line)?))),
    }
}

fn without_mutable<P>((line, holder): (usize, &str), inside: Type<P>) -> Result<Type<P>, Error> {
    match inside {
        Type::MutableReference(_) => {
            let construct = "mutable reference inside";
            let name = holder.to_string();
            let reason = Reason::Meaning { construct, name };
            Err(Error { line, reason })
        }
        inside => Ok(inside),
    }
}

fn written_tuple(parts: usize) -> String {
    match parts {
        1 => "(_,)".to_string(),
        parts => format!("({})", vec!["_"; parts].join(", ")),
    }
}

fn value_type<P: Parameter>(
    types: Types<'_>,
    name: &syntax::QualifiedName,
    arguments: &[syntax::Type],
) -> Result<Option<Type<P>>, Error> {
    let named = |id: &ParameterId| Type::Parameter(P::from(*id));
    if let Some(function) = P::function(types, name)
        && arguments.is_empty()
    {
        return Ok(Some(Type::Parameter(function)));
    }
    match (types.parameter(name), types.own, arguments) {
        (Some(id), _, []) => Ok(Some(named(&id))),
        (_, Some(own), []) if name.is_own() => Ok(Some(types.itself(own, name)?.given(&named))),
        _ => type_of_item(types, &types.item(name), name, arguments),
    }
}

fn type_of_item<P: Parameter>(
    types: Types<'_>,
    item: &NamedItem,
    name: &syntax::QualifiedName,
    arguments: &[syntax::Type],
) -> Result<Option<Type<P>>, Error> {
    let unsupported = |construct| {
        let line = name.line;
        let name = name.to_string();
        let reason = Reason::Meaning { construct, name };
        Error { line, reason }
    };
    let inside = |ty: Type<P>| {
        let inside = P::inside(without_mutable((name.line, &name.to_string()), ty)?);
        inside.map_err(|TooManyParts| unsupported("size of the type inside"))
    };
    let argument = |written| inside(ty(types, written)?);
    let library = match item {
        NamedItem::Library(library) => library.as_str(),
        NamedItem::Defined(id)
            if arguments.len() == types.definitions[id.0].1.generics.parameters.len() =>
        {
            let arguments = arguments.iter().map(argument);
            let arguments = arguments.collect::<Result<_, _>>();
            return arguments.map(|arguments| Some(Type::Defined(*id, arguments)));
        }
        NamedItem::Defined(_) => return Err(unsupported("number of type arguments for")),
        NamedItem::Module(_)
        | NamedItem::Trait(_)
        | NamedItem::Function(_)
        | NamedItem::Constant(_)
        | NamedItem::ConstantOfBlock(_)
        | NamedItem::LibraryFunction(_)
        | NamedItem::LibraryConstant(..)
        | NamedItem::IntErrorKind(_)
        | NamedItem::Variant(..) => {
            return Ok(None);
        }
    };
    let number = integer(library).map(Type::Integer);
    let number = number.or_else(|| float(library).map(Type::Float));
    let found = match (library, number, arguments) {
        ("bool", _, []) => Type::Bool,
        ("char", _, []) => Type::Char,
        ("ExitCode", _, []) => Type::ExitCode,
        (IntErrorKind::NAME, _, []) => Type::IntErrorKind,
        (_, _, []) if let Some(error) = ParseError::named(library) => Type::ParseError(error),
        ("String", _, []) => Type::String,
        (_, Some(number), []) => number,
        ("Box" | "HashSet" | "Option" | "Vec", _, [inside]) => {
            let inside = argument(inside)?;
            match library {
                "Box" => Type::Box(inside),
                "HashSet" => Type::HashSet(inside),
                "Option" => Type::Option(inside),
                _ => Type::Vec(inside),
            }
        }
        ("HashMap" | "Result", _, [first, second]) => {
            let (first, second) = (argument(first)?, argument(second)?);
            match library {
                "Result" => Type::Result(first, second),
                _ => Type::HashMap(first, second),
            }
        }
        (_, _, [end]) if let Some(kind) = RangeKind::named(library) => {
            let range = range_to(kind, argument(end)?);
            range.ok_or_else(|| unsupported("type argument of"))?
        }
        (
            "bool" | "char" | "String" | "Box" | "Option" | "Result" | "Vec" | "HashMap"
            | "HashSet",
            _,
            _,
        )
        | (_, Some(_), _) => return Err(unsupported("number of type arguments for")),
        _ => return Ok(None),
    };
    Ok(Some(found))
}

fn range_to<P: Parameter>(kind: RangeKind, end: Rc<Type<P>>) -> Option<Type<P>> {
    match &*end {
        Type::Integer(_) | Type::Float(_) | Type::Char => {}
        Type::Parameter(parameter) if parameter.is_omitted() => {}
        _ => return None,
    }
    Some(Type::Range(kind, end))
}

fn integer(name: &str) -> Option<Integer> {
    match name {
        "i8" => Some(Integer::I8),
        "i16" => Some(Integer::I16),
        "i32" => Some(Integer::I32),
        "i64" => Some(Integer::I64),
        "isize" => Some(Integer::Isize),
        "u8" => Some(Integer::U8),
        "u16" => Some(Integer::U16),
        "u32" => Some(Integer::U32),
        "u64" => Some(Integer::U64),
        "usize" => Some(Integer::Usize),
        _ => None,
    }
}

fn float(name: &str) -> Option<Float> {
    match name {
        "f32" | "std::f32" => Some(Float::F32),
        "f64" | "std::f64" => Some(Float::F64),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::program::Invoked;
    use crate::texts;
    use std::hash::{BuildHasher, RandomState};
    use std::rc::Rc;

    use super::*;
    use crate::collections::{Reading, reading};
    use crate::library::TupleSize;
    use crate::parse::parse;
    use crate::primitive::{Arithmetic, Equality, Logical, Operator, Ordering, Sign};
    use crate::program::{
        Base, Block, Call, Callee, ChangedBy, Checked, Condition, Constructed, Control, Effect,
        Expr, Failure, FieldPath, Kind, Let, Local, LocalId, Statement, Usage,
    };

    #[test]
    fn when_resolve_with_each_type_then_returns_its_type() {
        let cases = [
            ("bool", Type::Bool),
            ("i8", Type::Integer(Integer::I8)),
            ("i16", Type::Integer(Integer::I16)),
            ("i32", Type::Integer(Integer::I32)),
            ("i64", Type::Integer(Integer::I64)),
            ("isize", Type::Integer(Integer::Isize)),
            ("u8", Type::Integer(Integer::U8)),
            ("u16", Type::Integer(Integer::U16)),
            ("u32", Type::Integer(Integer::U32)),
            ("u64", Type::Integer(Integer::U64)),
            ("usize", Type::Integer(Integer::Usize)),
            ("char", Type::Char),
            ("String", Type::String),
            ("&str", Type::Reference(Rc::new(Type::Str))),
            ("&String", Type::Reference(Rc::new(Type::String))),
        ];
        for (written, ty) in cases {
            let source = format!("fn f(a: {written}) -> {written} {{ a }}");
            let expected = Function {
                module: ModuleId::ROOT,
                name: ExportedName::from("f"),
                type_parameters: vec![],
                functions: BTreeSet::new(),
                defaults: vec![],
                parsed: vec![],
                receiver: None,
                parameters: vec![LocalId(0)],
                locals: vec![Local {
                    name: "a".to_string(),
                    ty: ty.clone(),
                    usage: Usage::Read,
                    changed_by: ChangedBy::Nothing,
                }],
                result: Some(ty.clone()),
                body: Block {
                    statements: vec![],
                    value: Some(Box::new(Expr {
                        ty,
                        kind: Kind::Local(LocalId(0)),
                    })),
                },
            };
            let functions = vec![expected];
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(
                program,
                Ok(Program {
                    constants: Vec::new(),
                    main: None,
                    definitions: vec![],
                    traits: vec![],
                    functions,
                    holders: vec![],
                }),
                "{written}"
            );
        }
    }

    #[test]
    fn when_resolve_with_type_of_the_library_then_returns_it_with_its_arguments() {
        let byte = Rc::new(Type::Integer(Integer::U8));
        let option = Rc::new(Type::Option(byte.clone()));
        let boxed = Type::Option(Rc::new(Type::Box(option.clone())));
        let cases = [
            ("Option<u8>", Type::Option(byte.clone())),
            ("&Option<u8>", Type::Reference(option.clone())),
            ("Option<Option<u8>>", Type::Option(option.clone())),
            (
                "Option<&str>",
                Type::Option(Rc::new(Type::Reference(Rc::new(Type::Str)))),
            ),
            ("Box<u8>", Type::Box(byte.clone())),
            (
                "std::num::ParseIntError",
                Type::ParseError(ParseError::Integer),
            ),
            (
                "std::num::ParseFloatError",
                Type::ParseError(ParseError::Float),
            ),
            (
                "std::str::ParseBoolError",
                Type::ParseError(ParseError::Bool),
            ),
            ("std::num::IntErrorKind", Type::IntErrorKind),
            ("Option<Box<Option<u8>>>", boxed),
            ("Result<Option<u8>, u8>", Type::Result(option, byte)),
        ];
        for (written, ty) in cases {
            let source = format!("fn f(a: {written}) -> bool {{ true }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[0].ty, ty, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_types_of_the_library_then_returns_which_are_used() {
        let pair = LibraryType::Tuple(TupleSize::of(&AtLeastOne {
            first: (),
            more: vec![()],
        }));
        let option = &[LibraryType::Option][..];
        let result = &[LibraryType::Result][..];
        let both = &[LibraryType::Option, LibraryType::Result][..];
        let iterator = &[LibraryType::Iterator, LibraryType::Option][..];
        let parse_error = LibraryType::ParseError;
        let cases = [
            ("struct S { a: u8 }", &[][..]),
            ("struct S { a: Option<u8> }", option),
            ("enum E { A(Option<u8>, Result<u8, u8>) }", both),
            ("fn f(a: Result<Option<u8>, u8>) -> bool { true }", both),
            ("fn f(a: bool) -> Option<u8> { f(a) }", option),
            ("fn f() -> bool { None == Some(1u8) }", option),
            ("fn f() -> bool { Ok(1u8) == Err(true) }", result),
            ("fn f() -> bool { !({ None == Some(1u8) }) }", option),
            ("fn f(a: bool) -> bool { let b = Some(a); a }", option),
            ("fn f(a: bool) -> bool { f(Some(a) == None) }", option),
            (
                "fn f(a: bool) -> bool { if a { a } else { None == Some(a) } }",
                option,
            ),
            (
                "fn f(a: bool) -> bool { match a { true => a, _ => None == Some(a) } }",
                option,
            ),
            (
                "struct S { a: bool } fn f(a: bool) -> S { S { a: None == Some(a) } }",
                option,
            ),
            ("fn f(a: &Option<u8>) -> bool { true }", option),
            ("fn f(a: impl Fn(Option<u8>)) {}", option),
            ("fn f(a: impl Fn() -> Option<u8>) {}", option),
            (
                "fn f(a: (Option<u8>, u8)) -> bool { true }",
                &[LibraryType::Option, pair],
            ),
            ("fn f(a: Vec<(u8, u8)>) -> bool { true }", &[pair]),
            ("fn f(a: ()) -> bool { true }", &[]),
            (
                "fn f(a: &std::num::ParseIntError) {}",
                &[parse_error(ParseError::Integer), LibraryType::IntErrorKind],
            ),
            (
                "fn f() -> bool { Some(\"1\").unwrap().parse::<f32>().is_ok() }",
                &[
                    LibraryType::Option,
                    LibraryType::Result,
                    parse_error(ParseError::Float),
                ],
            ),
            (
                "fn f(a: &std::num::ParseFloatError) {}",
                &[parse_error(ParseError::Float)],
            ),
            (
                "fn f(a: &std::str::ParseBoolError) {}",
                &[parse_error(ParseError::Bool)],
            ),
            (
                "fn f(a: std::num::IntErrorKind) {}",
                &[LibraryType::IntErrorKind],
            ),
            ("fn f(a: Option<Result<u8, u8>>) -> bool { true }", both),
            ("fn f(a: Result<u8, Option<u8>>) -> bool { true }", both),
            (
                "enum E { A, B } struct S {} fn f(a: E) -> u8 { 1 + 2 }",
                &[],
            ),
            ("fn f(a: (u8, u8)) { let b = { a; }; }", &[pair]),
            ("fn f() -> Option<u8> { loop {} }", option),
            (
                "fn f(a: bool) -> bool { if a { return None == Some(a); } a }",
                option,
            ),
            (
                "fn f(a: Vec<u8>) { for b in a.iter().map(|c| c) {} }",
                iterator,
            ),
            (
                "fn f() { vec![Ok(1u8) == Err(true)].iter().map(|a| 1).next(); }",
                &[
                    LibraryType::Iterator,
                    LibraryType::Option,
                    LibraryType::Result,
                ],
            ),
            (
                "fn f() -> u8 { Ok::<u8, u8>(1).expect(Some(\"b\").unwrap()) }",
                both,
            ),
            ("trait T { fn f(&self, a: Option<u8>); }", option),
            ("trait T { fn f(&self) -> Result<u8, u8>; }", result),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let expected = expected.iter().copied().collect();
            assert_eq!(program.library(), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_constructors_then_returns_values_of_the_type_expected() {
        let byte = Rc::new(Type::Integer(Integer::U8));
        let option = Type::Option(byte.clone());
        let result = Type::Result(byte.clone(), Rc::new(Type::Bool));
        let one = || {
            let kind = Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude: 1,
            };
            let ty = Type::Integer(Integer::U8);
            Box::new(Expr { ty, kind })
        };
        let yes = || {
            let ty = Type::Bool;
            let kind = Kind::Bool(true);
            Box::new(Expr { ty, kind })
        };
        let missing = || Type::Integer(Integer::U8);
        let cases = [
            ("Option<u8>", "Some(1)", &option, Constructed::Some(one())),
            (
                "Option<u8>",
                "Option::Some(1)",
                &option,
                Constructed::Some(one()),
            ),
            (
                "Option<u8>",
                "Option::None {}",
                &option,
                Constructed::None(missing()),
            ),
            ("Option<u8>", "None", &option, Constructed::None(missing())),
            (
                "Option<u8>",
                "Option::None",
                &option,
                Constructed::None(missing()),
            ),
            (
                "Result<u8, bool>",
                "Ok(1)",
                &result,
                Constructed::Ok(one(), Type::Bool),
            ),
            (
                "Result<u8, bool>",
                "Err(true)",
                &result,
                Constructed::Err(yes(), missing()),
            ),
        ];
        for (written, text, ty, constructed) in cases {
            let source = format!("fn f() -> {written} {{ {text} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Expr {
                ty: ty.clone(),
                kind: Kind::Constructed(constructed),
            };
            assert_eq!(
                program.functions[0].body.value,
                Some(Box::new(expected)),
                "{text}"
            );
        }
    }

    #[test]
    fn when_resolve_with_question_mark_then_returns_what_the_function_returns_on_failure() {
        let byte = Rc::new(Type::Integer(Integer::U8));
        let cases = [
            (
                "Option<u8>",
                "Option<bool>",
                Type::Option(byte.clone()),
                Failure::None(Type::Bool),
            ),
            (
                "Result<u8, String>",
                "Result<bool, String>",
                Type::Result(byte.clone(), Rc::new(Type::String)),
                Failure::Err(Type::Bool),
            ),
        ];
        for (written, result, ty, failure) in cases {
            let source = format!("fn f(a: {written}) -> {result} {{ let b = a?; f(a) }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let kind = Kind::Local(LocalId(0));
            let operand = Box::new(Expr { ty, kind });
            let expected = Expr {
                ty: Type::Integer(Integer::U8),
                kind: Kind::Try { operand, failure },
            };
            let found = &program.functions[0].body.statements[0];
            let is_expected =
                matches!(found, Statement::Let(Let { init: Some(init), .. }) if *init == expected);
            assert!(is_expected, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_structs_that_lead_back_then_returns_the_field_that_closes_the_cycle_as_boxed()
     {
        let cases = [
            ("struct S { a: Option<u8> }", vec![]),
            ("struct S { b: T, a: Option<T> } struct T {}", vec![]),
            ("struct S { b: bool, a: Option<&'static S> }", vec!["A"]),
            ("struct S { a: Option<&'static (u8, S)> }", vec!["A"]),
            (
                "struct S { a: Option<&'static S>, b: Result<u8, Option<&'static S>> }",
                vec!["A", "B"],
            ),
            (
                "struct S { a: Option<&'static T> } struct T { b: Option<&'static S> }",
                vec!["B"],
            ),
            (
                "struct S { a: &'static T } struct T { c: U, b: Result<&'static S, u8> } struct U {}",
                vec!["B"],
            ),
            (
                "struct S { a: Option<&'static E> } enum E { B(Option<&'static S>) }",
                vec![],
            ),
        ];
        for (source, expected) in cases {
            let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
            let boxed = program.definitions.iter().flat_map(|definition| {
                let fields = match &definition.content {
                    Content::Struct { fields, .. } => &fields[..],
                    Content::Units(_) | Content::Variants { .. } => &[],
                };
                let boxed = fields
                    .iter()
                    .filter(|(field, _)| field.storage == Storage::Boxed);
                boxed.map(|(field, _)| field.name.to_string())
            });
            assert_eq!(boxed.collect::<Vec<_>>(), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_boxed_field_then_returns_it_as_boxed_where_it_is_read_or_set() {
        let source = "struct S { a: Option<&'static S> } fn f(s: S) -> S { S { a: s.a } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let stored = || StoredField {
            name: ExportedName::from("a"),
            storage: Storage::Boxed,
        };
        let of_struct = Type::Defined(TypeId(0), Vec::new());
        let reference = Type::Reference(Rc::new(of_struct.clone()));
        let read = Expr {
            ty: Type::Option(Rc::new(reference)),
            kind: Kind::Field {
                receiver: Box::new(Expr {
                    ty: of_struct,
                    kind: Kind::Local(LocalId(0)),
                }),
                field: stored(),
            },
        };
        let expected = Kind::Struct {
            name: ExportedName::from("S"),
            fields: vec![(stored(), read)],
        };
        assert_eq!(
            program.functions[0].body.value.as_ref().unwrap().kind,
            expected
        );
    }

    #[test]
    fn when_resolve_with_question_mark_on_error_then_returns_program_only_for_the_same_type() {
        let cases = [
            ("bool", "bool", true),
            ("Option<u8>", "Option<u8>", true),
            ("u8", "u16", false),
            ("&str", "String", false),
            ("&String", "&str", false),
            ("u8", "Option<u8>", false),
        ];
        for (found, expected, is_resolved) in cases {
            let source =
                format!("fn f(a: Result<u8, {found}>) -> Result<u8, {expected}> {{ Ok(\na\n?) }}");
            let refused = Error {
                line: 3,
                reason: Reason::Meaning {
                    construct: "conversion of the error by",
                    name: "?".to_string(),
                },
            };
            let error = resolve(&parse(0, &source).unwrap().items.into()).err();
            let expected = (!is_resolved).then_some(refused);
            assert_eq!(error, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_question_mark_on_integer_then_returns_program_unless_rust_converts_it() {
        for (integer, is_resolved) in [("i32", true), ("u8", true), ("i64", false)] {
            let source = format!("fn f() -> Result<u8, {integer}> {{ Err(1)? }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.is_ok(), is_resolved, "{integer}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_question_mark_on_other_types_then_returns_types_with_its_line() {
        let cases = [
            ("Option<u8>", "Result<u8, u8>"),
            ("Result<u8, u8>", "Option<u8>"),
            ("&Option<u8>", "Option<u8>"),
            ("Option<u8>", "u8"),
            ("u8", "Option<u8>"),
        ];
        for (written, result) in cases {
            let source = format!("fn f(a: {written}) -> {result} {{\na\n? }}");
            let reason = Reason::Types;
            let expected = Error { line: 3, reason };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_constructor_of_open_type_then_returns_the_type_of_its_later_use() {
        let cases = [
            ("let b = None; b == a", "Option<u8>"),
            ("let b = Some(1); b == a", "Option<u8>"),
            ("let b = None; let c = b; a == c", "Option<u8>"),
            (
                "let b = if true { None } else { Some(1) }; b == a",
                "Option<u8>",
            ),
            ("let b = Ok(1); b == a", "Result<u8, bool>"),
            ("let b = Err(true); b == a", "Result<u8, bool>"),
            ("let b = Some(None); b == Some(a)", "Option<u8>"),
        ];
        for (body, written) in cases {
            let source = format!("fn f(a: {written}) -> bool {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_type_expected_of_generic_call_then_returns_it_with_that_type_argument() {
        let cases = [
            ("let c: &str = g(a, b);", "let c: &str = g::<&str>(a, b);"),
            ("let c: &str = g(a, a);", "let c: &str = g::<&str>(a, a);"),
            ("let c: &str = g(b, b);", "let c: &str = g::<&str>(b, b);"),
            (
                "let c: &str = S { b }.k(a);",
                "let c: &str = S::<&str> { b }.k(a);",
            ),
            ("let c: &str = d.m(a);", "let c: &str = d.m::<&str>(a);"),
            ("let c: &str = d.c(a);", "let c: &str = d.c::<&str>(a);"),
            (
                "let c: &str = S::m(&d, a);",
                "let c: &str = S::m::<&str>(&d, a);",
            ),
            (
                "let c: S<&str> = S::n(a);",
                "let c: S<&str> = S::<&str>::n(a);",
            ),
            (
                "let c: S<&str> = S { b: a };",
                "let c: S<&str> = S::<&str> { b: a };",
            ),
            (
                "let c: E<&str> = E::A(a);",
                "let c: E<&str> = E::<&str>::A(a);",
            ),
            (
                "let c: Option<&str> = h(a);",
                "let c: Option<&str> = h::<&str>(a);",
            ),
            (
                "let c: Option<&str> = Some(g(a, b));",
                "let c: Option<&str> = Some(g::<&str>(a, b));",
            ),
            (
                "let c: Result<u8, &str> = Some(1).ok_or(g(a, b));",
                "let c: Result<u8, &str> = Some(1).ok_or(g::<&str>(a, b));",
            ),
            (
                "let c: (&str, &str) = (g(a, b), b);",
                "let c: (&str, &str) = (g::<&str>(a, b), b);",
            ),
            (
                "let c: (_, &str) = t(a, b);",
                "let c: (_, &str) = t::<&str>(a, b);",
            ),
            (
                "let c: &str = if d.b { g(a, b) } else { b };",
                "let c: &str = if d.b { g::<&str>(a, b) } else { b };",
            ),
            (
                "let c: &str = match d.b { true => { g(a, b) } _ => b };",
                "let c: &str = match d.b { true => { g::<&str>(a, b) } _ => b };",
            ),
            (
                "let c: &str = g(b, g(a, b));",
                "let c: &str = g::<&str>(b, g::<&str>(a, b));",
            ),
            (
                "let mut c = b; c = g(a, b);",
                "let mut c = b; c = g::<&str>(a, b);",
            ),
            (
                "let c: Vec<&str> = vec![g(a, b)];",
                "let c: Vec<&str> = vec![g::<&str>(a, b)];",
            ),
            ("Some(b) == h(a);", "Some(b) == h::<&str>(a);"),
            (
                "let c: &str = v(vec![a]);",
                "let c: &str = v::<&str>(vec![a]);",
            ),
            ("p(g(a, b));", "p(g::<&str>(a, b));"),
            ("return g(a, b);", "return g::<&str>(a, b);"),
            (
                "let c: &dyn D = g(&d, &U);",
                "let c: &dyn D = g::<&dyn D>(&d, &U);",
            ),
            (
                "let c: &str = y(a, || b);",
                "let c: &str = y::<&str>(a, || b);",
            ),
        ];
        for (body, explicit) in cases {
            let [found, expected] = [body, explicit].map(|body| {
                let source = format!(
                    "trait D {{}} struct U; impl D for U {{}} impl D for S<bool> {{}}
                    struct S<T> {{ b: T }} enum E<T> {{ A(T) }}
                    impl<T> S<T> {{
                        fn n(b: T) -> Self {{ S {{ b }} }}
                        fn k(self, a: T) -> T {{ a }}
                        fn m<V>(&self, a: V) -> V {{ a }}
                        fn c<V>(&mut self, a: V) -> V {{ a }}
                    }}
                    fn g<T>(a: T, b: T) -> T {{ a }}
                    fn h<T>(a: T) -> Option<T> {{ Some(a) }}
                    fn t<T>(a: T, b: T) -> (T, T) {{ (a, b) }}
                    fn y<T>(a: T, b: impl Fn() -> T) -> T {{ a }}
                    fn v<T>(mut a: Vec<T>) -> T {{ a.pop().unwrap() }}
                    fn p(a: &str) {{}}
                    fn f(a: &'static String, b: &'static str, mut d: S<bool>) -> &'static str {{
                        {body} b
                    }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found.functions.last(), expected.functions.last(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_type_that_generic_call_does_not_return_then_returns_that_of_arguments() {
        let cases = [
            ("let c = g(a, a);", "let c = g::<&String>(a, a);"),
            ("let c: &u8 = q(d);", "let c: &u8 = q::<u8>(d);"),
            (
                "let c: &str = y(|| a);",
                "let c: &str = y::<&String>(|| a);",
            ),
            (
                "let c: Box<dyn D> = x(U);",
                "let c: Box<dyn D> = x::<U>(U);",
            ),
            (
                "String::new() == g(b, b);",
                "String::new() == g::<&str>(b, b);",
            ),
            (
                "b == g(String::new(), String::new());",
                "b == g::<String>(String::new(), String::new());",
            ),
            ("vec![1u8] == g(e, e);", "vec![1u8] == g::<&[u8]>(e, e);"),
            ("vec![1u8] == U.m(e);", "vec![1u8] == U.m::<&[u8]>(e);"),
            (
                "e == g(vec![], vec![]);",
                "e == g::<Vec<u8>>(vec![], vec![]);",
            ),
            (
                "let (mut c, mut i) = (b, 1); (c, i) = (v(vec![a]), 2);",
                "let (mut c, mut i) = (b, 1); (c, i) = (v::<&String>(vec![a]), 2);",
            ),
            (
                "let (mut c, mut i) = (b, 1); (c, i) = (U.w(vec![a]), 2);",
                "let (mut c, mut i) = (b, 1); (c, i) = (U.w::<&String>(vec![a]), 2);",
            ),
        ];
        for (body, explicit) in cases {
            let [found, expected] = [body, explicit].map(|body| {
                let source = format!(
                    "trait D {{}} struct U; impl D for U {{}}
                    impl U {{
                        fn m<T>(&self, a: T) -> T {{ a }}
                        fn w<T>(&self, a: Vec<T>) -> T {{ v(a) }}
                    }}
                    fn g<T>(a: T, b: T) -> T {{ a }}
                    fn q<T>(a: &Box<T>) -> &Box<T> {{ a }}
                    fn x<T>(a: T) -> Box<T> {{ Box::new(a) }}
                    fn y<T>(a: impl Fn() -> T) -> T {{ a() }}
                    fn v<T>(mut a: Vec<T>) -> T {{ a.pop().unwrap() }}
                    fn f(a: &String, b: &str, d: &Box<u8>, e: &[u8]) {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found.functions.last(), expected.functions.last(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_call_assigned_to_part_of_tuple_then_returns_it_as_the_type_of_the_part() {
        let cases = [
            (
                "let c: &u8; (c, i) = (o(), 2);",
                "let c: &u8; (c, i) = (o::<u8>(), 2);",
            ),
            (
                "let c: &u8; (c, i) = (q(d), 2);",
                "let c: &u8; (c, i) = (&**q(d), 2);",
            ),
            (
                "let c: &u8; (c, i) = (s.r(), 2);",
                "let c: &u8; (c, i) = (&*s.r(), 2);",
            ),
            (
                "let c: S; (c, i) = (1u8.into(), 2);",
                "let c: S; (c, i) = (S::from(1u8), 2);",
            ),
            (
                "let c; (c, i) = ((1u8, 2u8), 2);",
                "let c: (u8, u8); (c, i) = ((1u8, 2u8), 2);",
            ),
        ];
        for (body, explicit) in cases {
            let [found, expected] = [body, explicit].map(|body| {
                let source = format!(
                    "struct S {{ b: u8 }}
                    impl S {{ fn r(&mut self) -> &mut u8 {{ &mut self.b }} }}
                    impl From<u8> for S {{ fn from(b: u8) -> S {{ S {{ b }} }} }}
                    fn o<'a, T>() -> &'a T {{ panic!() }}
                    fn q<T>(a: &Box<T>) -> &Box<T> {{ a }}
                    fn f(d: &Box<u8>, mut s: S, mut i: u8) {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found.functions.last(), expected.functions.last(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_type_known_later_beside_expected_type_then_returns_that_type_argument() {
        let cases = [
            (
                "let c: (u8, &str) = S { b: 1 }.p(a);",
                "let c: (u8, &str) = S { b: 1 }.p::<&str>(a);",
            ),
            (
                "let c: (_, &str) = S { b: 1u8 }.p(a);",
                "let c: (_, &str) = S { b: 1u8 }.p::<&str>(a);",
            ),
            (
                "let mut c = vec![(1, b)]; c.push(S { b: 1u8 }.p(a));",
                "let mut c = vec![(1, b)]; c.push(S { b: 1u8 }.p::<&str>(a));",
            ),
            (
                "let mut c = vec![(1, b)]; c.push(S { b: 1 }.p(a));",
                "let mut c = vec![(1, b)]; c.push(S { b: 1 }.p::<&str>(a));",
            ),
            (
                "let c: (f32, &str) = S { b: 1.0 }.p(a);",
                "let c: (f32, &str) = S { b: 1.0 }.p::<&str>(a);",
            ),
            (
                "let mut c = vec![(1.0, b)]; c.push(S { b: 1.0f32 }.p(a));",
                "let mut c = vec![(1.0, b)]; c.push(S { b: 1.0f32 }.p::<&str>(a));",
            ),
            (
                "let mut c = vec![(1.0, b)]; c.push(S { b: 1.0 }.p(a));",
                "let mut c = vec![(1.0, b)]; c.push(S { b: 1.0 }.p::<&str>(a));",
            ),
        ];
        for (body, explicit) in cases {
            let [found, expected] = [body, explicit].map(|body| {
                let source = format!(
                    "struct S<T> {{ b: T }}
                    impl<T> S<T> {{ fn p<U>(self, a: U) -> (T, U) {{ (self.b, a) }} }}
                    fn f(a: &'static String, b: &'static str) {{ {body} }}"
                );
                resolve(&parse(0, &source).unwrap().items.into()).unwrap()
            });
            assert_eq!(found.functions.last(), expected.functions.last(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_integer_that_nothing_sets_then_returns_it_as_i32() {
        let cases = [
            "let a = 1;",
            "1;",
            "let a = 1 < 2;",
            "let a = 1; let b = a + 1;",
            "let a = { 1 } == if true { 2 } else { 3 };",
            "let a = loop { break 1; };",
            "let a = match 1 { 1 => true, _ => false };",
            "let a = vec![1].len();",
            "let a; a = 1;",
            "for a in 0..3 {}",
            "let a = Some(1);",
            "let a = S { b: 1 };",
            "g(1);",
        ];
        for body in cases {
            let source = format!("struct S<T> {{ b: T }} fn g<T>(a: T) {{}} fn f() {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = format!("{:?}", program.functions[1].body);
            let types: Vec<&str> = found.split("Integer { ty: ").skip(1).collect();
            let is_i32 = |ty: &&str| ty.starts_with("I32,");
            assert!(
                !types.is_empty() && types.iter().all(is_i32),
                "{body}: {found}"
            );
        }
    }

    #[test]
    fn when_resolve_with_reference_to_string_in_constructor_then_returns_str_where_expected() {
        let accepted = [
            "g(Some(a))",
            "h(&Some(a))",
            "b == Some(a)",
            "let c: Option<&'static str> = Some(a); g(c)",
            "g(if true { None } else { Some(a) })",
            "g({ let c = 1u8; let d: u8 = c; Some(a) })",
            "g(match b { None => Some(a), _ => b })",
            "vec![\"\"] == vec![a]",
            "S { c: Some(a) } == S { c: b }",
            "E::A(Some(a)) == E::A(b)",
            "let c: Option<Option<&'static str>> = Some(Some(a)); true",
            "let c: Result<&'static str, &'static str> = Err(a); true",
        ];
        let source = |body| {
            format!(
                "#[derive(PartialEq)] struct S {{ c: Option<&'static str> }}
                #[derive(PartialEq)] enum E {{ A(Option<&'static str>) }}
                fn g(a: Option<&'static str>) -> bool {{ true }}
                fn h(a: &Option<&'static str>) -> bool {{ true }}
                fn f(a: &'static String, b: Option<&'static str>) -> bool {{\n{body}\n}}"
            )
        };
        for body in accepted {
            let program = resolve(&parse(0, &source(body)).unwrap().items.into());
            assert!(program.is_ok(), "{body}: {program:?}");
        }
        for body in ["Some(a) == b", "let c = Some(a); g(c)"] {
            let reason = Reason::Types;
            let expected = Error { line: 6, reason };
            let program = resolve(&parse(0, &source(body)).unwrap().items.into());
            assert_eq!(program, Err(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_items_named_as_in_the_library_then_returns_program_with_them() {
        for source in [
            "struct Option { a: u8 } fn f(a: Option) -> u8 { a.a }",
            "enum Option { Some(u8), None } fn f() -> Option { Option::Some(1) }",
            "enum Result { Ok, Err } fn f(a: Result) -> bool { match a { Result::Ok => true, _ => false } }",
            "fn Some(a: u8) -> bool { true } fn f() -> bool { Some(1) }",
            "enum Option { Some, None } fn f() -> Result<u8, u8> { Ok(1) }",
            "struct Range { a: u8 } fn f(a: Range) -> u8 { for b in 0..a.a {} a.a }",
        ] {
            let program = resolve(&parse(0, source).unwrap().items.into());
            assert!(program.is_ok(), "{source}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_type_of_most_parts_then_returns_error_only_above_the_limit() {
        let layers = [(128, true), (129, false)];
        let types = [("Option", "Option<", ">"), ("&[_]", "&[", "]")];
        for (name, open, close) in types {
            for (layers, is_resolved) in layers {
                let [open, close] = [open, close].map(|text| text.repeat(layers));
                let source = format!("fn f(a: {open}u8{close}) -> bool {{ true }}");
                let expected = Error {
                    line: 1,
                    reason: Reason::Meaning {
                        construct: "size of the type inside",
                        name: name.to_string(),
                    },
                };
                let error = resolve(&parse(0, &source).unwrap().items.into()).err();
                assert_eq!(error, (!is_resolved).then_some(expected), "{name} {layers}");
            }
        }
    }

    #[test]
    fn when_resolve_with_reference_to_a_large_named_closure_then_returns_error_with_its_name() {
        for (parts, is_resolved) in [(126, true), (127, false)] {
            let taken = format!("({})", "u8, ".repeat(parts));
            let source = format!("fn f<F: Fn({taken})>(\na: &F) {{}}");
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "size of the type inside",
                    name: "F".to_string(),
                },
            };
            let error = resolve(&parse(0, &source).unwrap().items.into()).err();
            assert_eq!(error, (!is_resolved).then_some(expected), "{parts}");
        }
    }

    #[test]
    fn when_resolve_with_body_that_wraps_a_large_type_then_returns_error_only_above_the_limit() {
        let cases = [
            ("let\nb; b = Some(a);", "let"),
            ("vec![a]\n.iter().count();", "Iterator"),
            ("(1..3)\n.flat_map(|b| Some(a)).count();", "flat_map"),
        ];
        for (body, name) in cases {
            for (parts, is_resolved) in [(126, true), (127, false)] {
                let taken = format!("({})", "u8, ".repeat(parts));
                let source = format!("fn f(a: {taken}) {{ {body} }}");
                let expected = Error {
                    line: 2,
                    reason: Reason::Meaning {
                        construct: "size of the type inside",
                        name: name.to_string(),
                    },
                };
                let error = resolve(&parse(0, &source).unwrap().items.into()).err();
                assert_eq!(error, (!is_resolved).then_some(expected), "{body} {parts}");
            }
        }
    }

    #[test]
    fn when_resolve_with_reference_or_tuple_around_a_large_type_then_returns_error_with_its_line() {
        let large = format!("({})", "u8, ".repeat(128));
        let cases = [
            (format!("({large},)"), "(_,)"),
            (format!("(u8, {large})"), "(_, _)"),
            (format!("&{large}"), "&"),
        ];
        for (written, name) in cases {
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "size of the type inside",
                    name: name.to_string(),
                },
            };
            let source = format!("fn f(\na: {written}) {{}}");
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved.err(), Some(expected), "{written}");
        }
    }

    #[test]
    fn when_resolve_with_tuples_then_returns_the_type_of_each_part_from_its_use() {
        let cases = [
            "let b = (1, 2); g(b.0); b",
            "let b: (u8, i8) = (1, 2); b",
            "let b = (a, -1); b",
            "(a, 1)",
            "let b = ((1, 2),); g(b.0.0); b.0",
            "let mut b = (1, 2); b.0 = a; b",
            "let b = (1, 2); b == (a, 1i8); b",
            "let (..) = (); (a, 1)",
        ];
        for body in cases {
            let source = format!("fn g(a: u8) {{}} fn f(a: u8) -> (u8, i8) {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program.err(), None, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_unit_type_then_returns_it_beside_a_reference_to_it() {
        let cases = [
            ("()", Type::Unit),
            ("&()", Type::Reference(Rc::new(Type::Unit))),
        ];
        for (written, expected) in cases {
            let source = format!("fn f(a: {written}) {{}}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[0].ty, expected, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_ordering_of_maps_or_sets_then_returns_types() {
        for ty in ["HashMap<u8, u8>", "HashSet<u8>"] {
            let source =
                format!("use std::collections::{{HashMap, HashSet}}; fn f(a: {ty}) {{\na < a; }}");
            let expected = Error {
                line: 2,
                reason: Reason::Types,
            };
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved, Err(expected), "{ty}");
        }
    }

    #[test]
    fn when_resolve_with_tuple_of_other_parts_then_returns_types() {
        for body in [
            "(a, true)",
            "(a,)",
            "(a, a, a)",
            "a",
            "()",
            "let b = (a, 1); b.1 = 1i8; b",
        ] {
            let source = format!("fn f(a: u8) -> (u8, u8) {{ {body} }}");
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            let resolved = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(resolved.err(), Some(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_structs_then_returns_their_fields_with_types() {
        let source = "struct S { b_c: Inner, a: &'static Inner, r#type: u8 } struct Inner {}";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let inner = TypeId(1);
        let expected = [
            Definition {
                debugged: None,
                by_hand: vec![],
                module: ModuleId::ROOT,
                type_parameters: Vec::new(),
                name: ExportedName::from("S"),
                content: Content::Struct {
                    fields: vec![
                        (
                            StoredField {
                                name: ExportedName::from("b_c"),
                                storage: Storage::Direct,
                            },
                            Type::Defined(inner, Vec::new()),
                        ),
                        (
                            StoredField {
                                name: ExportedName::from("a"),
                                storage: Storage::Direct,
                            },
                            Type::Reference(Rc::new(Type::Defined(inner, Vec::new()))),
                        ),
                        (
                            StoredField {
                                name: ExportedName::from("type"),
                                storage: Storage::Direct,
                            },
                            Type::Integer(Integer::U8),
                        ),
                    ],
                    methods: vec![],
                },
            },
            Definition {
                debugged: None,
                by_hand: vec![],
                module: ModuleId::ROOT,
                type_parameters: Vec::new(),
                name: ExportedName::from("Inner"),
                content: Content::Struct {
                    fields: vec![],
                    methods: vec![],
                },
            },
        ];
        assert_eq!(program.definitions, expected);
    }

    #[test]
    fn when_resolve_with_enum_then_returns_its_variants_with_named_fields() {
        let source = "enum E { A, B(u8, F), C { b_c: bool } } enum F { A, B(), C {} } enum G {}";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let name = |text: &str| ExportedName::from(text);
        let variants = vec![
            (name("EA"), vec![]),
            (
                name("EB"),
                vec![
                    (name("Field0"), Type::Integer(Integer::U8)),
                    (name("Field1"), Type::Defined(TypeId(1), Vec::new())),
                ],
            ),
            (name("EC"), vec![(name("BC"), Type::Bool)]),
        ];
        let methods = vec![];
        let units = Units::InOrder(["FA", "FB", "FC"].map(name).into());
        let contents = [
            ("E", Content::Variants { variants, methods }),
            ("F", Content::Units(units)),
            ("G", Content::Units(Units::InOrder(vec![]))),
        ];
        let expected = contents.map(|(text, content)| Definition {
            debugged: None,
            by_hand: vec![],
            module: ModuleId::ROOT,
            type_parameters: Vec::new(),
            name: name(text),
            content,
        });
        assert_eq!(program.definitions, expected);
    }

    #[test]
    fn when_resolve_with_discriminants_then_returns_the_number_of_each_variant() {
        let cases = [
            ("A = 1, B, C", [1, 2, 3]),
            ("A, B, C = 0x10", [0, 1, 16]),
            ("A, B = -5, C", [0, -5, -4]),
            ("A = 7isize, B = 3, C = 9", [7, 3, 9]),
            (
                "A = -9223372036854775808, B = 9223372036854775806, C",
                [-(1 << 63), (1 << 63) - 2, (1 << 63) - 1],
            ),
        ];
        for (variants, numbers) in cases {
            let source = format!("enum E {{ {variants} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let names = ["EA", "EB", "EC"].map(ExportedName::from);
            let units = AtLeastOne::new(names.into_iter().zip(numbers)).unwrap();
            let units = Units::Numbered(Integer::Isize, units);
            let expected = Content::Units(units);
            assert_eq!(program.definitions[0].content, expected, "{variants}");
        }
    }

    #[test]
    fn when_resolve_with_representation_then_returns_its_type_with_the_numbers() {
        let cases = [
            ("i8", "A = -128, B = 126, C", Integer::I8, [-128, 126, 127]),
            (
                "i16",
                "A = -32768, B = 32767, C = 0",
                Integer::I16,
                [-32768, 32767, 0],
            ),
            (
                "i32",
                "A = -2147483648, B, C = 2147483647",
                Integer::I32,
                [-(1 << 31), 1 - (1 << 31), (1 << 31) - 1],
            ),
            (
                "i64",
                "A = -9223372036854775808, B, C",
                Integer::I64,
                [-(1 << 63), 1 - (1 << 63), 2 - (1 << 63)],
            ),
            ("isize", "A, B, C = 7isize", Integer::Isize, [0, 1, 7]),
            ("u8", "A, B = 254, C", Integer::U8, [0, 254, 255]),
            ("u8", "A = 200u8, B(), C {}", Integer::U8, [200, 201, 202]),
            ("u8", "A, B, C", Integer::U8, [0, 1, 2]),
            ("u16", "A = 65535, B = 0, C", Integer::U16, [65535, 0, 1]),
            (
                "u32",
                "A = 4294967294, B, C = 0",
                Integer::U32,
                [4_294_967_294, 4_294_967_295, 0],
            ),
            (
                "u64",
                "A = 9223372036854775807, B, C = 18446744073709551615",
                Integer::U64,
                [(1 << 63) - 1, 1 << 63, (1 << 64) - 1],
            ),
            ("usize", "A, B = 1usize, C", Integer::Usize, [0, 1, 2]),
        ];
        for (hint, variants, of, numbers) in cases {
            let source = format!("#[repr({hint})] enum E {{ {variants} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let names = ["EA", "EB", "EC"].map(ExportedName::from);
            let units = AtLeastOne::new(names.into_iter().zip(numbers)).unwrap();
            let expected = Content::Units(Units::Numbered(of, units));
            assert_eq!(program.definitions[0].content, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_representation_then_returns_its_hint_with_its_line() {
        let cases = [
            ("#[repr(\nC)] struct S { a: u8 }", "C"),
            ("#[repr(\ntransparent)] struct S(u8);", "transparent"),
            ("#[repr(\nu8)] struct S(u8);", "u8"),
            ("#[repr(\nC)] enum E { A }", "C"),
            ("#[repr(\nalign(8), u8)] enum E { A }", "align"),
            ("#[repr(u8,\nC)] enum E { A }", "C"),
            ("#[repr(u8,\nu8)] enum E { A }", "u8"),
            ("#[repr(\nu8)] enum E { A(u8) }", "u8"),
            ("#[repr(\ni8)] enum E { A, B { a: u8 } }", "i8"),
            ("#[repr(\nu128)] enum E { A }", "u128"),
        ];
        for (source, name) in cases {
            let expected = Error {
                line: 2,
                reason: Reason::Meaning {
                    construct: "representation",
                    name: name.to_string(),
                },
            };
            let program = resolve(&parse(0, source).unwrap().items.into());
            assert_eq!(program, Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_discriminant_that_has_no_number_then_returns_its_variant() {
        let cases = [
            ("", "A = 9223372036854775807,\nB"),
            ("", "A,\nB = 9223372036854775808"),
            ("", "A,\nB = -9223372036854775809"),
            ("", "A,\nB = 340282366920938463463374607431768211455"),
            ("", "A(u8),\nB = 1"),
            ("#[repr(u8)]", "A = 255,\nB"),
            ("#[repr(u8)]", "A,\nB = 256"),
            ("#[repr(u8)]", "A,\nB = -1"),
            ("#[repr(i8)]", "A = 127,\nB"),
            ("#[repr(i8)]", "A,\nB = -129"),
            ("#[repr(u64)]", "A = 18446744073709551615,\nB"),
        ];
        for (representation, variants) in cases {
            let source = format!("{representation} enum E {{ {variants} }}");
            let (construct, name) = ("discriminant of", "B".to_string());
            let expected = Error {
                line: 2,
                reason: Reason::Meaning { construct, name },
            };
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert_eq!(program, Err(expected), "{variants}");
        }
    }

    #[test]
    fn when_resolve_with_discriminant_of_another_type_then_returns_types_with_its_line() {
        let cases = [
            "enum E { A,\nB = 1u8 }",
            "#[repr(u8)] enum E { A,\nB = 1i8 }",
            "#[repr(u8)] enum E { A,\nB = 1isize }",
        ];
        for source in cases {
            let expected = Error {
                line: 2,
                reason: Reason::Types,
            };
            let program = resolve(&parse(0, source).unwrap().items.into());
            assert_eq!(program, Err(expected), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_enum_that_contains_itself_then_returns_program() {
        for source in [
            "enum E { A, B(&'static E) }",
            "struct S { e: E } enum E { A, B(&'static S) }",
            "enum E { A, B(&'static S) } struct S { e: E }",
        ] {
            assert!(
                resolve(&parse(0, source).unwrap().items.into()).is_ok(),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_variants_then_returns_typed_values_in_the_order_written() {
        let u8 = Type::Integer(Integer::U8);
        let integer = |magnitude| Expr {
            ty: u8.clone(),
            kind: Kind::Integer {
                ty: Integer::U8,
                sign: Sign::Positive,
                magnitude,
            },
        };
        let name = |text: &str| ExportedName::from(text);
        let of_fields = |variant: &str, fields| {
            let name = name(variant);
            let direct = |(name, value)| {
                let storage = Storage::Direct;
                (StoredField { name, storage }, value)
            };
            let fields = Vec::into_iter(fields).map(direct).collect();
            (
                Type::Defined(TypeId(0), Vec::new()),
                Kind::Struct { name, fields },
            )
        };
        let cases = [
            ("E::A", of_fields("EA", vec![])),
            ("E::B(1, 2)", {
                let fields = ["Field0", "Field1"].map(name).into_iter();
                of_fields("EB", fields.zip([integer(1), integer(2)]).collect())
            }),
            ("E::C { b: 1, a: 2 }", {
                let fields = ["B", "A"].map(name).into_iter();
                of_fields("EC", fields.zip([integer(1), integer(2)]).collect())
            }),
            ("E::A {}", of_fields("EA", vec![])),
            ("G::A", {
                (Type::Defined(TypeId(1), Vec::new()), Kind::Unit(name("GA")))
            }),
            ("G::B()", {
                (Type::Defined(TypeId(1), Vec::new()), Kind::Unit(name("GB")))
            }),
        ];
        for (text, (ty, kind)) in cases {
            let source = format!(
                "enum E {{ A, B(u8, u8), C {{ a: u8, b: u8 }} }} enum G {{ A, B() }}
                fn f() -> bool {{ let b = {text}; true }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Expr { ty, kind };
            let found = &program.functions[0].body.statements[0];
            let is_expected =
                matches!(found, Statement::Let(Let { init: Some(init), .. }) if *init == expected);
            assert!(is_expected, "{text}");
        }
    }

    #[test]
    fn when_resolve_with_struct_named_as_a_type_of_rust_then_returns_the_struct() {
        let of_struct = Type::Defined(TypeId(0), Vec::new());
        let reference = Type::Reference(Rc::new(Type::Defined(TypeId(0), Vec::new())));
        let cases = [
            ("u8", "u8", of_struct.clone()),
            ("String", "String", of_struct),
            ("String", "&String", reference.clone()),
            ("str", "&str", reference),
        ];
        for (name, written, ty) in cases {
            let source = format!("fn f(a: {written}) -> {written} {{ a }} struct {name} {{}}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].result, Some(ty), "{source}");
        }
    }

    #[test]
    fn when_resolve_with_struct_that_contains_itself_then_returns_it_with_its_line() {
        let cases = [
            ("struct A { a: A }", "A", 1),
            ("struct A { a: &'static A }", "A", 1),
            ("struct A { a: (u8, A) }", "A", 1),
            ("struct A { b: B }\nstruct B { b: B }", "B", 2),
            (
                "struct A { b: B }\nstruct B { a: u8, c: C }\nstruct C { b: B }",
                "B",
                2,
            ),
            (
                "struct A {}\nstruct B { a: A, c: C }\nstruct C { a: A, b: B }",
                "B",
                2,
            ),
        ];
        for (source, name, line) in cases {
            let expected = Error {
                line,
                reason: Reason::Meaning {
                    construct: "struct that contains itself",
                    name: name.to_string(),
                },
            };
            assert_eq!(
                resolve(&parse(0, source).unwrap().items.into()),
                Err(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_struct_in_many_places_then_returns_program() {
        let source = "struct A { b: B, c: C, d: B } struct B { c: C } struct C { a: String }";
        assert!(resolve(&parse(0, source).unwrap().items.into()).is_ok());
    }

    #[test]
    fn when_resolve_with_same_go_name_then_returns_the_line_of_the_second() {
        for source in [
            "\nstruct IsLow {}\nfn is_low() -> bool { true }",
            "\nfn is_low() -> bool { true }\nstruct IsLow {}",
        ] {
            let error = resolve(&parse(0, source).unwrap().items.into()).unwrap_err();
            assert_eq!(error.line, 3, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_operators_then_returns_the_operands_they_take() {
        let i8 = Type::Integer(Integer::I8);
        let cases = [
            (
                "true && false",
                Operator::Logical(Logical::And),
                Type::Bool,
                (Kind::Bool(true), Kind::Bool(false)),
            ),
            (
                "false == true",
                Operator::Equality(Equality::Equal),
                Type::Bool,
                (Kind::Bool(false), Kind::Bool(true)),
            ),
            (
                "-1 < 2i8",
                Operator::Ordering(Ordering::Less),
                i8.clone(),
                (
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Negative,
                        magnitude: 1,
                    },
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 2,
                    },
                ),
            ),
            (
                "0x10i8 != 1_0",
                Operator::Equality(Equality::NotEqual),
                i8,
                (
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 16,
                    },
                    Kind::Integer {
                        ty: Integer::I8,
                        sign: Sign::Positive,
                        magnitude: 10,
                    },
                ),
            ),
        ];
        for (body, operator, ty, (left, right)) in cases {
            let source = format!("fn f() -> bool {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::Binary {
                    operator,
                    left: Box::new(Expr {
                        ty: ty.clone(),
                        kind: left,
                    }),
                    right: Box::new(Expr { ty, kind: right }),
                },
            });
            assert_eq!(program.functions[0].body.value, Some(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_let_of_integer_then_returns_type_from_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; let c = b; a == c }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let locals = program.functions[0].locals.iter();
        let types: Vec<&Type> = locals.map(|local| &local.ty).collect();
        assert_eq!(types, [&Type::Integer(Integer::I64); 3]);
    }

    #[test]
    fn when_resolve_with_literal_in_let_then_returns_it_with_the_type_of_its_later_use() {
        let source = "fn f(a: i64) -> bool { let b = 1; a == b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let init = Expr {
            ty: Type::Integer(Integer::I64),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        let found = &program.functions[0].body.statements[0];
        let is_expected =
            matches!(found, Statement::Let(Let { init: Some(found), .. }) if *found == init);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_resolve_with_call_then_returns_go_name_with_typed_arguments() {
        let source = "fn is_low(a: u8, b: bool) -> bool { !is_low(1, b) }";
        let functions = resolve(&parse(0, source).unwrap().items.into())
            .unwrap()
            .functions;
        let call = Kind::Call(Call {
            callee: Callee::Function(Invoked::Plain(ExportedName::from("is_low"))),
            arguments: vec![
                Expr {
                    ty: Type::Integer(Integer::U8),
                    kind: Kind::Integer {
                        ty: Integer::U8,
                        sign: Sign::Positive,
                        magnitude: 1,
                    },
                },
                Expr {
                    ty: Type::Bool,
                    kind: Kind::Local(LocalId(1)),
                },
            ],
        });
        let expected = Box::new(Expr {
            ty: Type::Bool,
            kind: Kind::Not(Box::new(Expr {
                ty: Type::Bool,
                kind: call,
            })),
        });
        assert_eq!(functions[0].body.value, Some(expected));
    }

    #[test]
    fn when_resolve_with_shadowed_local_then_returns_innermost() {
        let source = "fn f(a: bool) -> bool { let a = a; if a { let a = false; a } else { a } }";
        let functions = resolve(&parse(0, source).unwrap().items.into())
            .unwrap()
            .functions;
        let local = |id| Expr {
            ty: Type::Bool,
            kind: Kind::Local(LocalId(id)),
        };
        let then = Block {
            statements: vec![Statement::Let(Let {
                local: LocalId(2),
                init: Some(Expr {
                    ty: Type::Bool,
                    kind: Kind::Bool(false),
                }),
            })],
            value: Some(Box::new(local(2))),
        };
        let expected = Block {
            statements: vec![Statement::Let(Let {
                local: LocalId(1),
                init: Some(local(0)),
            })],
            value: Some(Box::new(Expr {
                ty: Type::Bool,
                kind: Kind::Control(Control::If {
                    conditions: Box::new(AtLeastOne {
                        first: Condition {
                            before: vec![],
                            checked: Checked::Holds(local(1)),
                        },
                        more: vec![],
                    }),
                    then,
                    otherwise: Block {
                        statements: vec![],
                        value: Some(Box::new(local(1))),
                    },
                }),
            })),
        };
        assert_eq!(functions[0].body, expected);
    }

    #[test]
    fn when_resolve_with_locals_then_returns_whether_each_is_read() {
        let source = "fn f(a: u8, b: u8) -> bool { let c = a; let d = c; let c = d; true }";
        let functions = resolve(&parse(0, source).unwrap().items.into())
            .unwrap()
            .functions;
        let usages: Vec<_> = functions[0]
            .locals
            .iter()
            .map(|local| (local.name.as_str(), local.usage))
            .collect();
        let expected = [
            ("a", Usage::Read),
            ("b", Usage::NeverRead),
            ("c", Usage::Read),
            ("d", Usage::Read),
            ("c", Usage::NeverRead),
        ];
        assert_eq!(usages, expected);
    }

    #[test]
    fn when_resolve_with_other_types_than_expected_then_returns_types() {
        let cases = [
            "true",
            "-true",
            "true + true",
            "a + true",
            "a * 1i8",
            "f(true)",
            "f(1i8)",
            "if 1 { 1 } else { 2 }",
            "if true { false } else { 1 }",
            "let b: u8 = 1i8; 1",
            "let b = a && true; 1",
            "let b = true || a; 1",
            "Some(1)",
            "let b = !Some(a); 1",
            "let b = Some(true) == Some(a); 1",
            "let b = a == true; 1",
            "let b = 1 == true; 1",
            "let b = 1; let c = b == a; let d = b == 1i8; 1",
            "let b = if true { a } else { 1i8 }; 1",
            "let b = { let c = 1i8; c } + a; 1",
            "format!(\"{}\", Some(a)); 1",
            "format!(\"{:1$}\", 1, a); 1",
        ];
        for body in cases {
            let source = format!("fn f(a: u8) -> u8 {{ {body} }}");
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_resolve_with_other_kinds_of_strings_then_returns_types() {
        let cases = [
            "let d: &str = a; true",
            "let d: String = b; true",
            "let d: &String = b; true",
            "let d: String = c; true",
            "let d = if true { a } else { b }; true",
            "let d = if true { c } else { a }; true",
            "g(a)",
            "a == c",
            "c == a",
            "a < b",
            "b < a",
            "*a == a",
            "*&vec![b][..] == b",
            "c < b",
            "b == 1",
            "1 == b",
            "b && true",
            "!b",
            "-a",
            "-b",
            "b + b",
            "a - b",
            "1 + b",
            "&1 as u8 == 1",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: String, b: &str, c: &String) -> bool {{ {body} }} fn g(a: &str) -> bool {{ true }}"
            );
            let expected = Error {
                line: 1,
                reason: Reason::Types,
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_resolve_with_strings_that_rust_compares_then_returns_operands_with_their_own_types() {
        let equal = ("==", Operator::Equality(Equality::Equal));
        let less = ("<", Operator::Ordering(Ordering::Less));
        let string = ("String", Type::String);
        let str = ("&str", Type::Reference(Rc::new(Type::Str)));
        let reference = ("&String", Type::Reference(Rc::new(Type::String)));
        let cases = [
            (equal, string.clone(), string.clone()),
            (equal, string.clone(), str.clone()),
            (equal, str.clone(), string.clone()),
            (equal, str.clone(), str.clone()),
            (equal, str.clone(), reference.clone()),
            (equal, reference.clone(), str.clone()),
            (equal, reference.clone(), reference.clone()),
            (less, string.clone(), string),
            (less, str.clone(), str.clone()),
            (less, str, reference.clone()),
            (less, reference.clone(), reference),
        ];
        for ((symbol, operator), (left, left_type), (right, right_type)) in cases {
            let source = format!("fn f(a: {left}, b: {right}) -> bool {{ a {symbol} b }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let local = |id, ty| {
                let kind = Kind::Local(LocalId(id));
                Box::new(Expr { ty, kind })
            };
            let expected = Kind::Binary {
                operator,
                left: local(0, left_type),
                right: local(1, right_type),
            };
            assert_eq!(
                program.functions[0].body.value.as_ref().unwrap().kind,
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_reference_to_string_where_str_is_expected_then_returns_program() {
        let cases = [
            "a",
            "let c: &str = a; c",
            "g(a)",
            "g(&b)",
            "if true { a } else { a }",
        ];
        for body in cases {
            let source = format!(
                "fn f(a: &String, b: String) -> &str {{ {body} }} fn g(a: &str) -> &str {{ a }}"
            );
            assert!(
                resolve(&parse(0, &source).unwrap().items.into()).is_ok(),
                "{body}"
            );
        }
    }

    #[test]
    fn when_resolve_with_let_of_strings_then_returns_type_of_the_variable() {
        let [str, string] = [Type::Str, Type::String].map(|to| Type::Reference(Rc::new(to)));
        let cases = [
            (r#"let b = "b";"#, str.clone()),
            ("let b = a;", string.clone()),
            ("let b: &str = a;", str.clone()),
            ("let b = &c;", string.clone()),
            ("let b = c;", Type::String),
            (r#"let b = if true { "b" } else { a };"#, str.clone()),
            (r#"let b = if true { a } else { "b" };"#, str),
            ("let b = if true { a } else { a };", string),
        ];
        for (binding, ty) in cases {
            let source = format!("fn f(a: &String, c: String) -> bool {{ {binding} true }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[2].ty, ty, "{binding}");
        }
    }

    #[test]
    fn when_resolve_with_methods_of_strings_then_returns_the_type_of_their_result() {
        let str = Type::Reference(Rc::new(Type::Str));
        let string = Type::Reference(Rc::new(Type::String));
        let of_text = reading::Alone::OfText;
        let methods = [
            ("len", reading::Alone::Len, Type::Integer(Integer::Usize)),
            ("is_empty", of_text(texts::Alone::IsEmpty), Type::Bool),
            ("to_string", of_text(texts::Alone::Itself), Type::String),
        ];
        for (written, of) in [("&str", str), ("String", Type::String), ("&String", string)] {
            for (name, method, ty) in methods.clone() {
                let method = Reading::Alone(method);
                let source = format!("fn f(a: {written}) -> bool {{ let b = a.{name}(); true }}");
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let receiver = Box::new(Expr {
                    ty: of.clone(),
                    kind: Kind::Local(LocalId(0)),
                });
                let kind = Kind::Read { receiver, method };
                let expected = Expr { ty, kind };
                let found = &program.functions[0].body.statements[0];
                let is_expected = matches!(found, Statement::Let(Let { init: Some(init), .. }) if *init == expected);
                assert!(is_expected, "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_other_structs_then_returns_types() {
        let cases = [
            "let c = I { b: 1 }; true",
            "let c = I { b: b }; true",
            "let c = E::B(1); true",
            "let c = E::C { b: 1 }; true",
            "let c: A = E::D; true",
            "e == G::A",
            "let c: B = a; true",
            "let c: A = r; true",
            "let c: &A = a; true",
            "let c: &A = &b; true",
            "let c = if true { a } else { b }; true",
            "a == b",
            "a == r",
            "a < b",
            r#"r == "r""#,
            r#""r" == r"#,
            "a == 1",
            "a && true",
            "!a",
            "!r",
            "let c = !(); true",
            "let c = !(true,); true",
            "-a",
            "a + a",
            "1 + a",
        ];
        for body in cases {
            let source = format!(
                "struct A {{}} struct B {{}} struct I {{ b: bool }}
                #[derive(PartialEq)] enum E {{ B(bool), C {{ b: bool }}, D }} enum G {{ A }}
                fn f(a: A, b: B, r: &A, e: E) -> bool {{ {body} }}"
            );
            let expected = Error {
                line: 3,
                reason: Reason::Types,
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_resolve_with_each_derive_of_rust_then_returns_program() {
        let source = "#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
            struct S {}";
        assert!(resolve(&parse(0, source).unwrap().items.into()).is_ok());
    }

    #[test]
    fn when_resolve_with_derived_equality_then_returns_comparison_of_structs() {
        let of_struct = Type::Defined(TypeId(0), Vec::new());
        let reference = Type::Reference(Rc::new(Type::Defined(TypeId(0), Vec::new())));
        let cases = [
            ("S", "==", of_struct.clone(), Equality::Equal),
            ("S", "!=", of_struct, Equality::NotEqual),
            ("&S", "==", reference, Equality::Equal),
        ];
        for (written, symbol, ty, equality) in cases {
            let source = format!(
                "#[derive(PartialEq)] struct S {{}} fn f(a: {written}) -> bool {{ a {symbol} a }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let [left, right] = [(); 2].map(|()| {
                let kind = Kind::Local(LocalId(0));
                Box::new(Expr {
                    ty: ty.clone(),
                    kind,
                })
            });
            let expected = Kind::Binary {
                operator: Operator::Equality(equality),
                left,
                right,
            };
            assert_eq!(
                program.functions[0].body.value.as_ref().unwrap().kind,
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_field_then_returns_its_go_name_with_its_type() {
        let [first, second] = [0, 1].map(TypeId);
        let receivers = [
            ("S", Type::Defined(first, Vec::new())),
            (
                "&S",
                Type::Reference(Rc::new(Type::Defined(first, Vec::new()))),
            ),
        ];
        let fields = [
            ("r#type", "type", Type::Integer(Integer::U8)),
            ("a", "a", Type::Defined(second, Vec::new())),
        ];
        for (written, of) in receivers {
            for (text, name, ty) in fields.clone() {
                let source = format!(
                    "struct S {{ r#type: u8, a: T }} struct T {{}}
                    fn f(s: {written}) -> bool {{ let b = s.{text}; true }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let receiver = Box::new(Expr {
                    ty: of.clone(),
                    kind: Kind::Local(LocalId(0)),
                });
                let field = ExportedName::from(name);
                let kind = Kind::Field {
                    receiver,
                    field: StoredField {
                        name: field,
                        storage: Storage::Direct,
                    },
                };
                let expected = Expr { ty, kind };
                let found = &program.functions[0].body.statements[0];
                let is_expected = matches!(found, Statement::Let(Let { init: Some(init), .. }) if *init == expected);
                assert!(is_expected, "{source}");
            }
        }
    }

    #[test]
    fn when_resolve_with_literal_next_to_field_then_returns_it_with_the_type_of_the_field() {
        let source = "struct S { a: i64 } fn f(s: S) -> bool { let b = 1; s.a == b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let ty = &program.functions[0].locals[1].ty;
        assert_eq!(*ty, Type::Integer(Integer::I64));
    }

    #[test]
    fn when_resolve_with_field_of_local_then_returns_the_local_as_read() {
        let source = "struct S { a: bool } fn f(s: S) -> bool { s.a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        assert_eq!(program.functions[0].locals[0].usage, Usage::Read);
    }

    #[test]
    fn when_resolve_with_struct_literal_then_returns_typed_values_in_the_order_written() {
        let source =
            "struct S { a: i64, r#type: T } struct T {} fn f() -> S { S { r#type: T {}, a: 1 } }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let inner = Expr {
            ty: Type::Defined(TypeId(1), Vec::new()),
            kind: Kind::Struct {
                name: ExportedName::from("T"),
                fields: vec![],
            },
        };
        let one = Expr {
            ty: Type::Integer(Integer::I64),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 1,
            },
        };
        let expected = Box::new(Expr {
            ty: Type::Defined(TypeId(0), Vec::new()),
            kind: Kind::Struct {
                name: ExportedName::from("S"),
                fields: vec![
                    (
                        StoredField {
                            name: ExportedName::from("type"),
                            storage: Storage::Direct,
                        },
                        inner,
                    ),
                    (
                        StoredField {
                            name: ExportedName::from("a"),
                            storage: Storage::Direct,
                        },
                        one,
                    ),
                ],
            },
        });
        assert_eq!(program.functions[0].body.value, Some(expected));
    }

    #[test]
    fn when_resolve_with_unsupported_literal_then_returns_the_line_of_its_cause() {
        let cases = [
            ("S {\n a: 1,\n b: 2,\n c: 3 }", "field", "c", 4),
            (
                "S {\n a: 1,\n a: 2,\n b: 3 }",
                "second value for field",
                "a",
                3,
            ),
            ("S {\n a: 1,\n c: 2,\n ..g() }", "field", "c", 3),
            ("S { a: 1,\n ..c }", "name", "c", 2),
            ("S {\n b: 1 }", "missing field", "a", 1),
            ("S {}", "missing field", "a", 1),
            ("T {}", "struct", "T", 1),
            ("u8 {}", "struct", "u8", 1),
            ("S { a,\n b }", "name", "b", 2),
        ];
        for (body, construct, name, line) in cases {
            let source = format!("struct S {{ a: u8, b: u8 }} fn f(a: u8) -> S {{ {body} }}");
            let name = name.to_string();
            let expected = Error {
                line,
                reason: Reason::Meaning { construct, name },
            };
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                Err(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn when_library_with_type_in_one_place_then_returns_it() {
        let cases = [
            "g::<Result<u8, bool>>();",
            "s.h::<Result<u8, bool>>(a);",
            "let b = s.h::<Result<u8, bool>>(a); b;",
            "t(Ok(1u8) == Err(true));",
            "t(a); t(Ok(1u8) == Err(true));",
            "Ok(1u8) == Err(true);",
            "return t(Ok(1u8) == Err(true));",
            "return { Ok(1u8) == Err(true); };",
            "a = Ok(1u8) == Err(true);",
            "v[if Ok(1u8) == Err(true) { 1 } else { 0 }] = a;",
            "v[if Ok(1u8) == Err(true) { 1 } else { 0 }] ^= a;",
            "a ^= Ok(1u8) == Err(true);",
            "n += if Ok(1u8) == Err(true) { 1 } else { 0 };",
            "v.push(Ok(1u8) == Err(true));",
            "w[if Ok(1u8) == Err(true) { 1 } else { 0 }].push(a);",
            "m.insert(Ok(1u8) == Err(true), a);",
            "m.insert(a, Ok(1u8) == Err(true));",
            "m.remove(&(Ok(1u8) == Err(true)));",
            "s.h::<u8>(Ok(1u8) == Err(true));",
            "s.k(Ok(1u8) == Err(true));",
            "let b = m.insert(Ok(1u8) == Err(true), a); b;",
            "let b = m.insert(a, Ok(1u8) == Err(true)); b;",
            "let b = m.remove(&(Ok(1u8) == Err(true))); b;",
            "let b = s.h::<u8>(Ok(1u8) == Err(true)); b;",
            "let b = w[if Ok(1u8) == Err(true) { 1 } else { 0 }].pop(); b;",
            "(if Ok(1u8) == Err(true) { 1f64 } else { 2.0 }).sqrt();",
            "1f64.max(if Ok(1u8) == Err(true) { 1.0 } else { 2.0 });",
            "f64::from_bits(if Ok(1u8) == Err(true) { 1 } else { 2 });",
            "if Ok(1u8) == Err(true) {}",
            "if a { t(Ok(1u8) == Err(true)); }",
            "if a {} else { t(Ok(1u8) == Err(true)); }",
            "match Ok(1u8) == Err(true) { true => {} false => {} }",
            "match a { true => t(Ok(1u8) == Err(true)), false => {} }",
            "match a { true if Ok(1u8) == Err(true) => {} _ => {} }",
            "match a { true => {} _ => t(Ok(1u8) == Err(true)) }",
            "while Ok(1u8) == Err(true) {}",
            "while a { t(Ok(1u8) == Err(true)); }",
            "loop { t(Ok(1u8) == Err(true)); }",
            "let b = loop { break Ok(1u8) == Err(true); }; b;",
            "for i in if Ok(1u8) == Err(true) { 1 } else { 0 }..2u8 { i; }",
            "for i in 0..id(if Ok(1u8) == Err(true) { 1 } else { 0 }) { i; }",
            "for b in &vec![Ok(1u8) == Err(true)] { b; }",
            "for b in &mut vec![Ok(1u8) == Err(true)] { *b = a; }",
            "{ let b = Ok(1u8) == Err(true); b; }",
            r#"println!("{}", Ok(1u8) == Err(true));"#,
            r#"panic!("{}", Ok(1u8) == Err(true));"#,
            r#"let b = format!("{}", Ok(1u8) == Err(true)); b;"#,
            "let b = (Ok(1u8) == Err(true), a); b;",
            "let (b, _) = id((Ok(1u8) == Err(true), a)); b;",
            "let b = Some(Ok(1u8) == Err(true)); b;",
            "let b = vec![Ok(1u8) == Err(true)]; b;",
            "let b = vec![Ok(1u8) == Err(true); 2]; b;",
            "let b = Some(t(Ok(1u8) == Err(true))); b;",
            "let b = Some({ t(Ok(1u8) == Err(true)); }); b;",
            "let b = &(Ok(1u8) == Err(true)); b;",
            "let b = !(Ok(1u8) == Err(true)); b;",
            "let b = v[if Ok(1u8) == Err(true) { 1 } else { 0 }]; b;",
            "let b = (Ok(1u8) == Err(true)) as u8; b;",
            "let b = (if Ok(1u8) == Err(true) { 1 } else { 0 }) + n; b;",
            "let b = n + (if Ok(1u8) == Err(true) { 1 } else { 0 }); b;",
            "let b = S { a: Ok(1u8) == Err(true) }; b;",
            "(s, n) = (S { a: Ok(1u8) == Err(true) }, 1);",
            "s = S { ..if Ok(1u8) == Err(true) { s } else { S { a } } };",
            "if let 1 = { Ok(1u8) == Err(true); n } {}",
            "if let b = Ok(1u8) == Err(true) && b {}",
            "while a && let 1 = { Ok(1u8) == Err(true); n } {}",
            "let 1 = { Ok(1u8) == Err(true); n } else { return };",
            "let 1 = n else { t(Ok(1u8) == Err(true)); return };",
            "t(matches!({ Ok(1u8) == Err(true); n }, 1));",
            "t(matches!(n, 1 if Ok(1u8) == Err(true)));",
            "t(Some(Ok(1u8) == Err(true)).is_some());",
            "t(Some(Ok(1u8) == Err(true)).unwrap());",
            "t(Some(a).unwrap_or(Ok(1u8) == Err(true)));",
            "t(Some(Ok(1u8) == Err(true)).unwrap_or(a));",
            "m.entry(Ok(1u8) == Err(true)).and_modify(|c| *c = true);",
            "m.entry(a).and_modify(|c| *c = Ok(1u8) == Err(true)).and_modify(|c| *c = true);",
            "m.entry(a).and_modify(|c| *c = true).and_modify(|c| *c = Ok(1u8) == Err(true));",
            "m.entry(Ok(1u8) == Err(true)).and_modify(|c| *c = true).or_insert(a);",
            "m.entry(a).and_modify(|c| *c = Ok(1u8) == Err(true)).and_modify(|c| *c = true).or_insert(a);",
            "m.entry(a).and_modify(|c| *c = true).and_modify(|c| *c = Ok(1u8) == Err(true)).or_insert(a);",
            "m.entry(a).and_modify(|c| *c = true).or_insert(Ok(1u8) == Err(true));",
            "m.retain(|_, _| Ok(1u8) == Err(true));",
            "u.retain(|_| Ok(1u8) == Err(true));",
        ];
        for body in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; struct S {{ a: bool }}
                impl S {{ fn h<T>(&mut self, a: bool) -> bool {{ a }} fn k(&mut self, a: bool) {{}} }}
                fn g<T>() {{}} fn id<T>(a: T) -> T {{ a }} fn t(a: bool) {{}}
                fn f(mut a: bool, mut n: u8, mut s: S, mut v: Vec<bool>, mut w: Vec<Vec<bool>>,
                    mut m: HashMap<bool, bool>, mut u: HashSet<bool>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            let used = program.map(|program| program.library().contains(&LibraryType::Result));
            assert_eq!(used, Ok(true), "{body}");
        }
    }

    #[test]
    fn when_library_with_type_in_a_field_or_the_base_of_an_update_then_returns_it() {
        let cases = [
            "S { a: Some(1) == None, ..s }",
            "S { ..match Some(1) { _ => s } }",
        ];
        for body in cases {
            let source = format!("struct S {{ a: bool }} fn f(s: S) -> S {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.library(), [LibraryType::Option].into(), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_struct_update_then_returns_the_fields_kept_from_the_base() {
        let [a, b] = ["a", "b"].map(|name| StoredField {
            name: ExportedName::from(name),
            storage: Storage::Direct,
        });
        let cases = [
            ("S { ..s }", vec![], vec![a.clone(), b.clone()]),
            ("S { b: true, ..s }", vec![b.clone()], vec![a.clone()]),
            ("S { b: true, a: true, ..s }", vec![b, a], vec![]),
        ];
        for (body, given, kept) in cases {
            let source = format!("struct S {{ a: bool, b: bool }} fn f(s: S) -> S {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let ty = Type::Defined(TypeId(0), vec![]);
            let fields = given.into_iter().map(|field| {
                let kind = Kind::Bool(true);
                let ty = Type::Bool;
                (field, Expr { ty, kind })
            });
            let kind = Kind::Update {
                name: ExportedName::from("S"),
                fields: fields.collect(),
                kept,
                base: Base::Place(FieldPath {
                    local: LocalId(0),
                    fields: vec![],
                }),
            };
            let expected = Some(Box::new(Expr { ty, kind }));
            assert_eq!(program.functions[0].body.value, expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_base_that_is_a_place_then_returns_its_local_with_the_fields() {
        let cases = [
            ("s", 0, vec![]),
            ("*r", 1, vec![]),
            ("*&s", 0, vec![]),
            ("t.s", 2, vec!["s"]),
            ("(*u).t.s", 3, vec!["t", "s"]),
        ];
        for (base, local, fields) in cases {
            let source = format!(
                "struct S {{ a: u8 }} struct T {{ s: S }} struct U {{ t: T }}
                fn f(s: S, r: &S, t: T, u: &U) -> S {{ S {{ ..{base} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let fields = fields.into_iter().map(|name| StoredField {
                name: ExportedName::from(name),
                storage: Storage::Direct,
            });
            let expected = Base::Place(FieldPath {
                local: LocalId(local),
                fields: fields.collect(),
            });
            let value = program.functions[0].body.value.as_ref().unwrap();
            let is_expected = matches!(&value.kind, Kind::Update { base, .. } if *base == expected);
            assert!(is_expected, "{base}: {value:?}");
        }
    }

    #[test]
    fn when_resolve_with_base_that_is_no_place_then_returns_it_as_a_value() {
        for base in [
            "g()",
            "R { a: 1 }",
            "v[0].s",
            "s.clone()",
            "{ let b = 1; s }",
        ] {
            let source = format!(
                "#[derive(Clone)] struct S {{ a: u8, s: R }} #[derive(Clone)] struct R {{ a: u8 }}
                fn g() -> R {{ R {{ a: 1 }} }} fn f(s: R, v: &[S]) -> R {{ R {{ ..{base} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let value = program.functions[1].body.value.as_ref().unwrap();
            let is_value = matches!(
                &value.kind,
                Kind::Update {
                    base: Base::Value(_),
                    ..
                }
            );
            assert!(is_value, "{base}: {value:?}");
        }
    }

    #[test]
    fn when_resolve_with_base_of_generic_struct_then_returns_it_with_its_type() {
        let source =
            "struct S<T> { a: T, b: u8 } fn f(s: S<i64>) -> i64 { let t = S { b: 1, ..s }; t.a }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let locals = &program.functions[0].locals;
        assert_eq!(locals[1].ty, locals[0].ty);
    }

    #[test]
    fn when_resolve_with_field_from_reference_to_string_where_str_is_expected_then_returns_program()
    {
        let source = "struct S { a: &'static str } fn f(a: &'static String) -> S { S { a } }";
        assert!(resolve(&parse(0, source).unwrap().items.into()).is_ok());
    }

    #[test]
    fn when_resolve_with_local_as_value_of_field_then_returns_the_local_as_read() {
        for body in ["S { a: b }", "S { a }"] {
            let source = format!("struct S {{ a: u8 }} fn f(a: u8, b: u8) -> S {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let locals = program.functions[0].locals.iter();
            let read = locals.filter(|local| local.usage == Usage::Read);
            assert_eq!(read.count(), 1, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_borrow_of_struct_then_returns_reference_to_it() {
        let source = "struct S {} fn f(a: S) -> bool { let b = &a; true }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let operand = Box::new(Expr {
            ty: Type::Defined(TypeId(0), Vec::new()),
            kind: Kind::Local(LocalId(0)),
        });
        let expected = Expr {
            ty: Type::Reference(Rc::new(Type::Defined(TypeId(0), Vec::new()))),
            kind: Kind::Borrow(operand),
        };
        let found = &program.functions[0].body.statements[0];
        let is_expected =
            matches!(found, Statement::Let(Let { init: Some(found), .. }) if *found == expected);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_resolve_with_dereference_then_returns_the_value_behind_the_reference() {
        let cases = [
            ("&String", Type::String),
            ("&S", Type::Defined(TypeId(0), Vec::new())),
        ];
        for (written, ty) in cases {
            let source = format!("struct S {{}} fn f(a: {written}) -> bool {{ let b = *a; true }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let operand = Box::new(Expr {
                ty: Type::Reference(Rc::new(ty.clone())),
                kind: Kind::Local(LocalId(0)),
            });
            let kind = Kind::Dereference(operand);
            let expected = Expr { ty, kind };
            let found = &program.functions[0].body.statements[0];
            let is_expected =
                matches!(found, Statement::Let(Let { init: Some(init), .. }) if *init == expected);
            assert!(is_expected, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_borrow_then_returns_reference_to_the_string() {
        let program = resolve(
            &parse(0, "fn f(a: String) -> &String { &a }")
                .unwrap()
                .items
                .into(),
        )
        .unwrap();
        let operand = Box::new(Expr {
            ty: Type::String,
            kind: Kind::Local(LocalId(0)),
        });
        let expected = Box::new(Expr {
            ty: Type::Reference(Rc::new(Type::String)),
            kind: Kind::Borrow(operand),
        });
        assert_eq!(program.functions[0].body.value, Some(expected));
    }

    #[test]
    fn when_resolve_with_unsupported_meaning_then_returns_construct() {
        let cases = [
            ("fn f(a: f128) -> bool { true }", "type", "f128"),
            ("fn f(a: f64<u8>) {}", "number of type arguments for", "f64"),
            ("fn f() { 1.5u8; }", "type", "u8"),
            (
                "fn f() { match 1.5 { 1.5f16 => 1, _ => 2 }; }",
                "type",
                "f16",
            ),
            (
                "fn f() { match 1.5 { ..1.5f16 => 1, _ => 2 }; }",
                "type",
                "f16",
            ),
            ("fn f(a: bool) { a as f64; }", "cast to", "float"),
            ("fn f(a: f64) { a as char; }", "cast to", "char"),
            ("fn f() { 1.5.b(); }", "method of a float", "b"),
            ("enum E { A(u128) }", "type", "u128"),
            ("fn f(a: Rc<u8>) -> bool { true }", "type", "Rc"),
            (
                "fn f(a: std::rc::Rc<u8>) -> bool { true }",
                "type",
                "std::rc::Rc",
            ),
            (
                "fn f(a: &a::Vec<u8>) -> bool { true }",
                "reference to",
                "a::Vec",
            ),
            ("use a::Vec;", "use of", "a::Vec"),
            ("fn f() -> usize { a!() }", "macro", "a"),
            ("fn f(a: u8) { a as u128; }", "type", "u128"),
            ("fn f(a: u8) { a as bool; }", "cast to", "bool"),
            ("fn f<T>(a: u8) { a as T; }", "cast to", "T"),
            ("fn f<T>(a: T) { a as u8; }", "cast of", "T"),
            ("fn f(a: E) { a as u8; } enum E { A(u8) }", "cast of", "E"),
            ("fn f(a: S) { a as u8; } struct S { a: u8 }", "cast of", "S"),
            ("fn f(a: u8) { a as E; } enum E { A }", "cast to", "E"),
            ("fn f(a: String) { a as u8; }", "cast of", "String"),
            ("fn f(a: &str) { a as u8; }", "cast of", "str"),
            ("fn f(a: &mut [u8]) { a as u8; }", "cast of", "[_]"),
            (
                "fn f(a: std::process::ExitCode) { a as u8; }",
                "cast of",
                "ExitCode",
            ),
            ("fn f(a: u32) { a as char; }", "cast to", "char"),
            ("fn f(a: char) { a as bool; }", "cast to", "bool"),
            ("fn f() { let a = Some(1); a as u8; }", "cast of", "Option"),
            ("fn f() { a::println!() }", "macro", "a::println"),
            ("fn f() { format!(\"{:x?}\", 1); }", "format option", "x?"),
            ("fn f() { format!(\"{} {}\", 1); }", "missing argument", "1"),
            (
                "fn f(a: u8) { format!(\"{a} {}\"); }",
                "missing argument",
                "0",
            ),
            ("fn f() { format!(\"{}\", 1, 2); }", "unused argument", "1"),
            ("fn f() { format!(\"\", a = 2); }", "unused argument", "a"),
            ("fn f() { format!(\"{a}\"); }", "name", "a"),
            ("fn f() -> Vec<u8> { Vec::of(1) }", "path", "Vec::of"),
            ("fn f() -> Vec<u8> { Vec::new }", "path", "Vec::new"),
            ("fn f() -> Vec<u8> { Vec::new(1) }", "path", "Vec::new"),
            (
                "fn f() -> bool { let a = HashMap::of(1); true }",
                "path",
                "HashMap::of",
            ),
            (
                "fn f(a: Vec<u8>) -> bool { let b: HashSet<u8> = HashSet::from(a); true }",
                "path",
                "HashSet::from",
            ),
            (
                "fn f() -> usize { let a = Vec::new(); a.len() }",
                "type argument of",
                "Vec",
            ),
            (
                "fn f() { let a = None; match a { Some((b, _)) => {} None => {} } }",
                "type argument of",
                "(..)",
            ),
            (
                "fn f() -> usize { let a = HashMap::new(); a.len() }",
                "type argument of",
                "HashMap",
            ),
            (
                "fn f() -> usize { let a = HashSet::new(); a.len() }",
                "type argument of",
                "HashSet",
            ),
            (
                "fn f(a: Vec) -> bool { true }",
                "number of type arguments for",
                "Vec",
            ),
            (
                "fn f(a: HashMap<u8>) -> bool { true }",
                "number of type arguments for",
                "HashMap",
            ),
            (
                "fn f(a: HashSet<u8, u8>) -> bool { true }",
                "number of type arguments for",
                "HashSet",
            ),
            (
                "fn f(a: Vec<u8>) { a.capacity(); }",
                "method of a Vec",
                "capacity",
            ),
            ("fn f(a: Vec<u8>) { a.push(); }", "method of a Vec", "push"),
            (
                "fn f(a: &[u8]) { a.chunks(1); }",
                "method of a slice",
                "chunks",
            ),
            ("fn f(a: &[u8]) { a.push(1); }", "method of a slice", "push"),
            (
                "fn f(mut a: HashMap<u8, u8>) { a.reserve(1); }",
                "method of a HashMap",
                "reserve",
            ),
            (
                "fn f(a: HashSet<u8>) { a.contains_key(&1); }",
                "method of a HashSet",
                "contains_key",
            ),
            ("fn f(a: Vec<u8>) { a.b; }", "field of a Vec", "b"),
            ("fn f(a: &[u8]) { a.b; }", "field of a slice", "b"),
            (
                "fn f(a: HashMap<u8, u8>) { a.b; }",
                "field of a HashMap",
                "b",
            ),
            ("fn f(a: HashSet<u8>) { a.b; }", "field of a HashSet", "b"),
            ("fn f(a: Vec<u8>) { a < a; }", "ordering of", "Vec"),
            ("fn f(a: ()) { a < a; }", "ordering of", "()"),
            (
                "fn f(a: std::num::ParseIntError) { a < a; }",
                "ordering of",
                "ParseIntError",
            ),
            (
                "fn f(a: std::num::IntErrorKind) { a < a; }",
                "ordering of",
                "IntErrorKind",
            ),
            (
                "fn f(a: std::num::IntErrorKind) { a as u8; }",
                "cast of",
                "IntErrorKind",
            ),
            (
                "fn f(a: std::process::ExitCode) { a < a; }",
                "ordering of",
                "ExitCode",
            ),
            ("fn f(a: (u8, Vec<u8>)) { a < a; }", "ordering of", "Vec"),
            ("fn f(a: (u8,)) { a.max(a); }", "method of a tuple", "max"),
            ("fn f(a: (u8, u8)) { a.2; }", "field of a tuple", "2"),
            ("fn f(a: ()) { a.max(a); }", "method of a tuple", "max"),
            ("fn f(a: ()) { a.0; }", "field of a tuple", "0"),
            ("fn f(a: &[u8]) { a < a; }", "ordering of", "[_]"),
            ("fn f(a: &mut [u8]) { a < a; }", "ordering of", "[_]"),
            (
                "fn f(a: Vec<(u8, u8)>) { for (b,) in a {} }",
                "number of fields for",
                "(_, _)",
            ),
            (
                "fn f(a: HashMap<u8, u8>) { for (b,) in a {} }",
                "number of fields for",
                "(_, _)",
            ),
            (
                "fn f(a: (u8,)) { let (b, .., c) = a; }",
                "number of fields for",
                "(_,)",
            ),
            (
                "fn f(a: Option<u8>) { for b in a {} }",
                "loop over",
                "Option",
            ),
            (
                "fn f(a: Result<u8, u8>) { for b in a {} }",
                "loop over",
                "Result",
            ),
            (
                "fn f(a: Option) -> bool { true }",
                "number of type arguments for",
                "Option",
            ),
            (
                "fn f(a: Result<u8>) -> bool { true }",
                "number of type arguments for",
                "Result",
            ),
            ("fn f(a: Option<Rc<u8>>) -> bool { true }", "type", "Rc"),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a.or(a) }",
                "method of an Option",
                "or",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { b.and(b) }",
                "method of a Result",
                "and",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a.b }",
                "field of an Option",
                "b",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { b.a }",
                "field of a Result",
                "a",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a < a }",
                "ordering of",
                "Option",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { b >= b }",
                "ordering of",
                "Result",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a == Option::Ok(1) }",
                "path",
                "Option::Ok",
            ),
            (
                "fn f() -> Option<u8> { Option::Some { a: 1 } }",
                "field",
                "a",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a == Some }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { a == Some(1, 2) }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>) -> bool { match a { Option::Some { b: 1 } => true, _ => false } }",
                "field",
                "b",
            ),
            (
                "fn f(a: Option<u8>) -> bool { match a { Option::Some {} => true, _ => false } }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>) -> bool { match a { Option::Some => true, _ => false } }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>) -> bool { match a { Option::Some(1, 2) => true, _ => false } }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match a { Some => true, _ => false } }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match a { Some(c, d) => true, _ => false } }",
                "number of fields for",
                "Some",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match a { S(c) => true, _ => false } }",
                "pattern",
                "S",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { None == None }",
                "type argument of",
                "None",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { let c = None; c == Some(c) }",
                "size of the type inside",
                "None",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match None { Some(c) => c < c, _ => true } }",
                "type argument of",
                "None",
            ),
            (
                "fn f(a: u8) -> bool { match None { Some(c) => c + 1 == a, _ => true } }",
                "operator on a value without a known type",
                "+",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match None { Some(c) => c.d(), _ => true } }",
                "method of a value without a known type",
                "d",
            ),
            (
                "fn f(a: Option<u8>, b: Result<u8, u8>) -> bool { match None { Some(c) => c.d, _ => true } }",
                "field of a value without a known type",
                "d",
            ),
            (
                "struct S {} fn f(a: Option<S>) -> bool { a == None }",
                "equality of",
                "S",
            ),
            (
                "struct S {} fn f(a: &Result<u8, S>) -> bool { a == a }",
                "equality of",
                "S",
            ),
            (
                "struct Option {} fn f(a: Option) -> bool { Option::None == a }",
                "path",
                "Option::None",
            ),
            (
                "struct Option {} fn f() -> bool { None == Some(1u8) }",
                "second item named in Go",
                "Option",
            ),
            (
                "struct IntErrorKindZero {} fn f(a: std::num::ParseIntError) {}",
                "second item named in Go",
                "IntErrorKindZero",
            ),
            (
                "struct Range {} fn f() -> bool { (1..2) == (2..3) }",
                "second item named in Go",
                "Range",
            ),
            (
                "fn ok(a: Result<u8, u8>) -> bool { true }",
                "second item named in Go",
                "Ok",
            ),
            (
                "fn f(a: u8<u8>) -> bool { true }",
                "number of type arguments for",
                "u8",
            ),
            (
                "struct S {} fn f(a: &S<u8>) -> bool { true }",
                "number of type arguments for",
                "S",
            ),
            ("enum E { A { a: u128 } }", "type", "u128"),
            ("#[derive(Serialize)] enum E {}", "derive of", "Serialize"),
            ("#[derive(crate)] enum E {}", "derive of", "crate"),
            (
                "enum E { A } fn f(a: E) -> bool { a == a }",
                "equality of",
                "E",
            ),
            (
                "enum E { A } fn f(a: E) -> bool { a.b }",
                "field of an enum",
                "b",
            ),
            (
                "enum E { A(u8) } fn f(a: &E) -> bool { a.b }",
                "field of an enum",
                "b",
            ),
            (
                "enum E { A } fn f(a: E) -> bool { a.b() }",
                "method of an enum",
                "b",
            ),
            (
                "enum E { A(u8) } fn f(a: &E) -> bool { a.b() }",
                "method of an enum",
                "b",
            ),
            ("enum E { A } fn f() -> E { E::B }", "path", "E::B"),
            ("fn f() -> E { E::A }", "type", "E"),
            ("fn f() -> String { String::new(1) }", "path", "String::new"),
            ("fn f() -> String { Foo::bar() }", "path", "Foo::bar"),
            (
                "enum E { A(u8) } fn f() -> E { E::A }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f() -> E { E::A(1, 2) }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A { a: u8 } } fn f() -> E { E::A { b: 1 } }",
                "field",
                "b",
            ),
            (
                "enum E { A { a: u8 } } fn f() -> E { E::A {} }",
                "missing field",
                "a",
            ),
            ("enum E { A } fn f() -> E { E {} }", "struct", "E"),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A(b, .., c) => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A(u8) } fn f(a: E) -> u8 { match a { E::A(b, c) => 1 } }",
                "number of fields for",
                "A",
            ),
            (
                "enum E { A { a: u8 } } fn f(a: E) -> u8 { match a { E::A { b } => 1 } }",
                "field",
                "b",
            ),
            (
                "enum E { A } fn f(a: E) -> u8 { match a { E::B => 1 } }",
                "path",
                "E::B",
            ),
            ("fn f(a: u8) -> u8 { match a { 1x => 1 } }", "type", "x"),
            ("fn f(a: u8) -> u8 { match b { _ => 1 } }", "name", "b"),
            ("fn f(a: u8) -> u8 { match a { _ => b } }", "name", "b"),
            (
                "fn f(a: u8) -> u8 { match a { b => 1, _ => b } }",
                "name",
                "b",
            ),
            (
                "enum E { A(bool) } fn f(a: &E) -> bool { match a { E::A(b) => b < b } }",
                "ordering of",
                "bool",
            ),
            (
                "enum E { A(&'static E) } fn f(a: &E) -> bool { match a { E::A(b) => b == b } }",
                "equality of",
                "E",
            ),
            (
                "enum E { A(&'static E) } fn f(a: &E) -> &E { match a { E::A(b) => &b } }",
                "operator on a reference",
                "&",
            ),
            (
                "enum E { A(bool) } fn f(a: &E) -> bool { match a { E::A(b) => b.c() } }",
                "method of a bool",
                "c",
            ),
            ("enum E { A(E) } fn f() -> E { E::A(b) }", "name", "b"),
            (
                "#[derive(Debug, Serialize)] struct S {}",
                "derive of",
                "Serialize",
            ),
            (
                "#[derive(Eq, PartialOrd)] struct S {} fn f(a: S) -> bool { a == a }",
                "equality of",
                "S",
            ),
            (
                "#[derive(PartialEq, PartialOrd)] struct S {} fn f(a: S) -> bool { a < a }",
                "ordering of",
                "S",
            ),
            ("struct S { a: T }", "type", "T"),
            ("struct S { a: &'static T }", "reference to", "T"),
            (
                "struct S {} fn f(a: S) -> bool { a == a }",
                "equality of",
                "S",
            ),
            (
                "struct S {} fn f(a: &S) -> bool { a != a }",
                "equality of",
                "S",
            ),
            (
                "struct S {} fn f(a: S) -> bool { a < a }",
                "ordering of",
                "S",
            ),
            (
                "struct S {} fn f(a: &S) -> bool { a >= a }",
                "ordering of",
                "S",
            ),
            ("struct S { a: u8 } fn f(s: S) -> u8 { s.b }", "field", "b"),
            ("struct S { a: u8 } fn f(s: &S) -> u8 { s.b }", "field", "b"),
            ("fn f(a: bool) -> bool { a.b }", "field of a bool", "b"),
            ("fn f(a: char) -> bool { a.b }", "field of a char", "b"),
            ("fn f(a: char) { a.b(); }", "method of a char", "b"),
            (
                "fn f(a: std::process::ExitCode) { a.b }",
                "field of an ExitCode",
                "b",
            ),
            (
                "fn f(a: std::process::ExitCode) { a.b(); }",
                "method of an ExitCode",
                "b",
            ),
            (
                "fn f(a: std::num::ParseIntError) { a.b }",
                "field of an error of `parse`",
                "b",
            ),
            (
                "fn f(a: std::num::ParseIntError) { a.b(); }",
                "method of an error of `parse`",
                "b",
            ),
            (
                "fn f(a: std::num::ParseFloatError) { a.kind(); }",
                "method of an error of `parse`",
                "kind",
            ),
            (
                "fn f(a: std::num::IntErrorKind) { a.b }",
                "field of an enum",
                "b",
            ),
            (
                "fn f(a: std::num::IntErrorKind) { a.b(); }",
                "method of an enum",
                "b",
            ),
            (
                "fn f() { std::num::IntErrorKind::B }",
                "path",
                "std::num::IntErrorKind::B",
            ),
            (
                "#[derive(Default)] struct S { a: std::num::ParseIntError } fn f() { S::default(); }",
                "default of",
                "ParseIntError",
            ),
            (
                "fn f() { std::process::ExitCode::B }",
                "path",
                "std::process::ExitCode::B",
            ),
            (
                "fn f(a: char<u8>) {}",
                "number of type arguments for",
                "char",
            ),
            ("fn f(a: u8) -> bool { a.b }", "field of an integer", "b"),
            ("fn f() -> bool { 1.b }", "field of an integer", "b"),
            ("fn f(a: String) -> bool { a.b }", "field of a string", "b"),
            ("fn f(a: &str) -> bool { a.b }", "field of a string", "b"),
            ("fn f(a: &String) -> bool { a.b }", "field of a string", "b"),
            ("fn f() -> bool { a.b }", "name", "a"),
            (
                "struct S {} fn f(a: S) -> bool { a.b() }",
                "method of a struct",
                "b",
            ),
            (
                "struct S {} fn f(a: &S) -> usize { a.len() }",
                "method of a struct",
                "len",
            ),
            ("fn f() -> u128 { a }", "type", "u128"),
            ("fn f(a: f32) -> bool { a.b }", "field of a float", "b"),
            ("fn f(a: str) -> bool { true }", "type", "str"),
            ("fn f() -> bool { let a: u128 = b; true }", "type", "u128"),
            ("fn f() -> bool { 1u128 == 2 }", "type", "u128"),
            ("fn f() -> bool { b }", "name", "b"),
            ("fn f() -> bool { let b = b; true }", "name", "b"),
            ("fn f() -> bool { !b }", "name", "b"),
            ("fn f() -> i8 { -b }", "name", "b"),
            ("fn f() -> bool { b && true }", "name", "b"),
            ("fn f() -> bool { b == true }", "name", "b"),
            ("fn f() -> bool { 1 < b }", "name", "b"),
            ("fn f(a: u8) -> u8 { f(b) }", "name", "b"),
            (
                "fn f() -> bool { if b { true } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { b } else { false } }",
                "name",
                "b",
            ),
            (
                "fn f() -> bool { if true { let a = true; a } else { a } }",
                "name",
                "a",
            ),
            ("fn f() -> bool { !{ let a = b; a } }", "name", "b"),
            ("fn f() -> bool { !{ let a = true; b } }", "name", "b"),
            ("fn f() -> bool { ({ let a = true; a }) == a }", "name", "a"),
            ("fn f() -> bool { true < false }", "ordering of", "bool"),
            (
                r#"fn f() -> bool { &"a" == b }"#,
                "operator on a reference",
                "&",
            ),
            ("fn f() -> bool { &b == b }", "name", "b"),
            ("fn f() -> bool { *b == b }", "name", "b"),
            (
                "fn f(a: &str) -> bool { *a == *a }",
                "operator on a string",
                "*",
            ),
            ("fn f(a: String) -> String { a + b }", "name", "b"),
            (
                "fn f(a: u8) -> u8 { a.isqrt(b) }",
                "method of an integer",
                "isqrt",
            ),
            (
                "fn f() -> i32 { 1.pow(2) }",
                "method of an integer without a known type",
                "pow",
            ),
            (
                "fn f<T>(a: T) -> String { a.to_string() }",
                "method of a type parameter",
                "to_string",
            ),
            (
                "struct S {} fn f(a: S) -> String { a.to_string() }",
                "method of a struct",
                "to_string",
            ),
            (
                "fn f(a: bool) -> bool { a.not() }",
                "method of a bool",
                "not",
            ),
            (
                "fn f(a: &str) -> bool { a.split_at(1) }",
                "method of a string",
                "split_at",
            ),
            (
                "fn f(a: String) -> bool { a.split_at(1) }",
                "method of a string",
                "split_at",
            ),
            (
                "fn f(a: &String) -> bool { a.split_at(1) }",
                "method of a string",
                "split_at",
            ),
            ("fn f(a: &str) -> bool { b.len() }", "name", "b"),
            (
                "fn f(a: &str) -> usize { a.len(1) }",
                "number of arguments for",
                "len",
            ),
            ("fn f() -> bool { g() }", "function", "g"),
            ("fn f(a: u8) -> u8 { f() }", "number of arguments for", "f"),
            (
                "fn f(a: u8) -> u8 { f(1, 2) }",
                "number of arguments for",
                "f",
            ),
        ];
        for (source, construct, name) in cases {
            let name = name.to_string();
            let expected = Error {
                line: 1,
                reason: Reason::Meaning { construct, name },
            };
            assert_eq!(
                resolve(&parse(0, source).unwrap().items.into()),
                Err(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_two_of_one_go_name_then_returns_the_line_of_both() {
        let cases = [
            (
                "fn a_b() -> bool { true } fn aB() -> bool { true }",
                "second item named in Go",
                "AB",
            ),
            ("enum E { A_B, AB }", "second item named in Go", "EAB"),
            (
                "enum E { AB } enum EA { B }",
                "second item named in Go",
                "EAB",
            ),
            (
                "enum E { A } fn e_a() -> bool { true }",
                "second item named in Go",
                "EA",
            ),
            (
                "enum E { A { a_b: u8, aB: u8 } }",
                "second field named in Go",
                "AB",
            ),
            (
                "struct S {} fn s() -> bool { true }",
                "second item named in Go",
                "S",
            ),
            ("struct S {} struct S {}", "second item named in Go", "S"),
            (
                "struct S { a_b: u8, aB: u8 }",
                "second field named in Go",
                "AB",
            ),
            ("struct S { a: u8, a: u8 }", "second field named in Go", "A"),
        ];
        for (source, construct, name) in cases {
            let expected = Error {
                line: 1,
                reason: Reason::Clash {
                    construct,
                    name: name.to_string(),
                    first: 1,
                },
            };
            assert_eq!(
                resolve(&parse(0, source).unwrap().items.into()),
                Err(expected),
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_arithmetic_then_returns_literal_of_the_other_type() {
        let ty = Type::Integer(Integer::I64);
        let local = || Expr {
            ty: ty.clone(),
            kind: Kind::Local(LocalId(0)),
        };
        let three = || Expr {
            ty: ty.clone(),
            kind: Kind::Integer {
                ty: Integer::I64,
                sign: Sign::Positive,
                magnitude: 3,
            },
        };
        for (body, left, right) in [("a * 3", local(), three()), ("3 * a", three(), local())] {
            let source = format!("fn f(a: i64) -> bool {{ let b = {body}; b == a }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Expr {
                ty: ty.clone(),
                kind: Kind::Arithmetic {
                    operator: Arithmetic::Multiply,
                    left: Box::new(left),
                    right: Box::new(right),
                },
            };
            let found = &program.functions[0].body.statements[0];
            let is_expected = matches!(found, Statement::Let(Let { init: Some(found), .. }) if *found == expected);
            assert!(is_expected, "{body}");
        }
    }

    #[test]
    fn when_resolve_with_not_then_returns_the_type_of_the_value() {
        let cases = [
            ("!a", Type::Integer(Integer::U8)),
            ("!&a", Type::Integer(Integer::U8)),
            ("!1", Type::Integer(Integer::I32)),
            ("!b", Type::Bool),
        ];
        for (value, expected) in cases {
            let source = format!("fn f(a: u8, b: &bool) {{ let c = {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[2].ty, expected, "{value}");
        }
    }

    #[test]
    fn when_resolve_with_cast_of_literal_then_returns_the_type_of_the_literal() {
        let cases = [
            ("3000000000 as u64", Integer::U64),
            ("-1 as i64", Integer::I64),
            ("!0 as u16", Integer::U16),
            ("- -1 as i16", Integer::I16),
            ("{ 1 } as u8", Integer::U8),
            ("{ let a = 1; 2 } as u8", Integer::U8),
            ("300i64 as u8", Integer::I64),
            ("(1 + 2) as u8", Integer::I32),
            ("if true { 1 } else { 2 } as u8", Integer::I32),
        ];
        for (value, expected) in cases {
            let source = format!("fn f() {{ let c = {value}; }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let is_expected = matches!(
                &program.functions[0].body.statements[..],
                [Statement::Let(Let { init: Some(Expr { kind: Kind::Cast(operand), .. }), .. })]
                    if operand.ty == Type::Integer(expected)
            );
            assert!(is_expected, "{value}: {:?}", program.functions[0].body);
        }
    }

    #[test]
    fn when_resolve_with_cast_to_a_type_known_later_then_returns_that_type() {
        let cases = [
            "let c: u16 = a as _;",
            "let c = a as _; g(c);",
            "let c = a as _; let d: u16 = c;",
            "let c; c = a as _; g(c);",
        ];
        for statements in cases {
            let source = format!("fn g(a: u16) {{}} fn f(a: u8) {{ {statements} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let expected = Type::Integer(Integer::U16);
            assert_eq!(program.functions[1].locals[1].ty, expected, "{statements}");
        }
    }

    #[test]
    fn when_resolve_with_own_type_of_generic_struct_then_returns_the_arguments_of_the_impl() {
        let cases = [
            "let b = Self { a: None };",
            "let b = Self::g();",
            "let b: Self = S { a: None };",
        ];
        for statement in cases {
            let source = format!(
                "struct S<T> {{ a: Option<T> }} impl<T> S<T> {{ fn g() -> S<T> {{ S {{ a: None }} }} }}
                impl S<u16> {{ fn f() {{ {statement} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions.iter().flat_map(|f| f.locals.iter());
            let local = locals.find(|local| local.name == "b").unwrap();
            let expected = Type::Defined(TypeId(0), vec![Rc::new(Type::Integer(Integer::U16))]);
            assert_eq!(local.ty, expected, "{statement}");
        }
    }

    #[test]
    fn when_resolve_with_omitted_type_in_a_body_then_returns_what_its_use_sets() {
        let number = Rc::new(Type::Integer(Integer::U16));
        let cases = [
            ("let c: _ = a;", (*number).clone()),
            ("let c: _; c = a;", (*number).clone()),
            ("let c: &_ = &a;", Type::Reference(Rc::clone(&number))),
            (
                "let c: Vec<_> = Vec::new(); g(c);",
                Type::Vec(Rc::clone(&number)),
            ),
            (
                "let c = Vec::<_>::new(); g(c);",
                Type::Vec(Rc::clone(&number)),
            ),
            (
                "let c = Option::<_>::default(); h::<_>(c, a);",
                Type::Option(Rc::clone(&number)),
            ),
            (
                "let c = |b: _| -> _ { b }; c(a);",
                Type::Function {
                    parameters: vec![Rc::clone(&number)],
                    result: Some(Rc::clone(&number)),
                    effect: Effect::Nothing,
                },
            ),
        ];
        for (statements, expected) in cases {
            let source = format!(
                "fn g(a: Vec<u16>) {{}} fn h<T>(a: Option<T>, b: T) {{}} fn f<A, B>(b: A, a: u16) {{ {statements} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let mut locals = program.functions[2].locals.iter();
            let local = locals.find(|local| local.name == "c").unwrap();
            assert_eq!(local.ty, expected, "{statements}");
        }
    }

    #[test]
    fn when_resolve_with_omitted_type_in_a_declaration_then_returns_error_with_its_line() {
        let line = RandomState::new().hash_one("line") as u8;
        let blank = "\n".repeat(line.into());
        let cases = [
            "fn f(a: _) {}",
            "fn f() -> &_ { &1 }",
            "fn f(a: impl Fn(Vec<_>)) {}",
            "struct S { a: _ }",
            "struct S; impl From<_> for S { fn from(a: u8) -> S { S } }",
        ];
        for source in cases {
            let source = format!("{blank}{source}");
            let error = resolve(&parse(0, &source).unwrap().items.into()).unwrap_err();
            let expected = Error {
                line: usize::from(line) + 1,
                reason: Reason::Meaning {
                    construct: "type in a declaration",
                    name: "_".to_string(),
                },
            };
            assert_eq!(error, expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_minus_then_returns_literal_only_for_the_innermost() {
        let ty = Type::Integer(Integer::I8);
        let lowest = Kind::Integer {
            ty: Integer::I8,
            sign: Sign::Negative,
            magnitude: 128,
        };
        let cases = [("-(-128)", lowest), ("-a", Kind::Local(LocalId(0)))];
        for (body, operand) in cases {
            let source = format!("fn f(a: i8) -> i8 {{ {body} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let operand = Box::new(Expr {
                ty: ty.clone(),
                kind: operand,
            });
            let kind = Kind::Negative(operand);
            let expected = Box::new(Expr {
                ty: ty.clone(),
                kind,
            });
            assert_eq!(program.functions[0].body.value, Some(expected), "{body}");
        }
    }

    #[test]
    fn when_resolve_with_if_of_integers_then_returns_one_type_for_all_branches() {
        let ty = Type::Integer(Integer::I64);
        let integer = |magnitude| {
            let sign = Sign::Positive;
            let kind = Kind::Integer {
                ty: Integer::I64,
                sign,
                magnitude,
            };
            Box::new(Expr {
                ty: ty.clone(),
                kind,
            })
        };
        let block = |magnitude| Block {
            statements: vec![],
            value: Some(integer(magnitude)),
        };
        let bool = |value| Expr {
            ty: Type::Bool,
            kind: Kind::Bool(value),
        };
        let source = "fn f(a: i64) -> bool { let b = if true { 1 } else { 2 }; a == b }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let kind = Kind::Control(Control::If {
            conditions: Box::new(AtLeastOne {
                first: Condition {
                    before: vec![],
                    checked: Checked::Holds(bool(true)),
                },
                more: vec![],
            }),
            then: block(1),
            otherwise: block(2),
        });
        let expected = Expr {
            ty: ty.clone(),
            kind,
        };
        let found = &program.functions[0].body.statements[0];
        let is_expected =
            matches!(found, Statement::Let(Let { init: Some(found), .. }) if *found == expected);
        assert!(is_expected, "{found:?}");
    }

    #[test]
    fn when_resolve_with_collections_then_returns_their_types() {
        let byte = Rc::new(Type::Integer(Integer::U8));
        let vec = Rc::new(Type::Vec(byte.clone()));
        let map = Type::HashMap(Rc::new(Type::String), vec.clone());
        let set = Type::HashSet(Rc::new(Type::String));
        let cases = [
            ("Vec<u8>", Type::Vec(byte.clone())),
            ("&Vec<u8>", Type::Reference(vec.clone())),
            ("&[u8]", Type::Reference(Rc::new(Type::Slice(byte)))),
            ("&[Vec<u8>]", Type::Reference(Rc::new(Type::Slice(vec)))),
            ("HashMap<String, Vec<u8>>", map.clone()),
            ("std::collections::HashMap<String, Vec<u8>>", map),
            ("HashSet<String>", set.clone()),
            ("std::collections::HashSet<String>", set),
        ];
        for (written, ty) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; fn f(a: {written}) -> bool {{ true }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            assert_eq!(program.functions[0].locals[0].ty, ty, "{written}");
        }
    }

    #[test]
    fn when_resolve_with_own_types_named_as_collections_then_returns_them() {
        for name in ["Vec", "HashMap", "HashSet"] {
            let source = format!("struct {name} {{ a: u8 }} fn f(a: {name}) -> bool {{ true }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let ty = &program.functions[0].locals[0].ty;
            assert_eq!(*ty, Type::Defined(TypeId(0), Vec::new()), "{name}");
        }
    }

    #[test]
    fn when_resolve_with_full_path_beside_own_type_then_returns_the_type_of_the_path() {
        let source = "struct HashMap { a: u8 }
            fn f(a: std::collections::HashMap<u8, bool>) -> bool { true }";
        let program = resolve(&parse(0, source).unwrap().items.into()).unwrap();
        let [key, value] = [Type::Integer(Integer::U8), Type::Bool].map(Rc::new);
        assert_eq!(program.functions[0].locals[0].ty, Type::HashMap(key, value));
    }

    #[test]
    fn when_resolve_with_definitions_that_share_then_returns_the_methods_go_needs() {
        let both = vec![Derived::Clone, Derived::Equality];
        let cases = [
            ("struct A { a: Vec<u8> }", both.clone()),
            ("struct A { a: HashMap<u8, u8> }", both.clone()),
            ("struct A { b: B } struct B { a: Vec<u8> }", both.clone()),
            ("enum A { B(Option<B>) } enum B { C(Vec<A>) }", both),
            ("struct A { a: &'static [u8] }", vec![Derived::Equality]),
            (
                "struct A { b: &'static B } struct B { a: Vec<u8> }",
                vec![Derived::Equality],
            ),
            ("struct A { a: u8 }", vec![]),
            ("struct A { a: Option<&'static A> }", vec![]),
        ];
        for (definitions, expected) in cases {
            let derived = "#[derive(Clone, PartialEq)] ";
            let definitions = definitions.replace("struct", &format!("{derived}struct"));
            let definitions = definitions.replace("enum", &format!("{derived}enum"));
            let source = format!("use std::collections::HashMap; {definitions}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let content = &program.definitions[0].content;
            let derives = [Derived::Clone, Derived::Equality].into_iter();
            let methods = derives.filter(|derived| content.needed(*derived).is_some());
            assert_eq!(methods.collect::<Vec<_>>(), expected, "{source}");
        }
    }

    #[test]
    fn when_resolve_with_key_that_can_be_one_in_go_then_returns_program() {
        let cases = [
            "bool",
            "i8",
            "&'static str",
            "String",
            "K",
            "E",
            "Option<K>",
            "Result<u8, E>",
            "()",
            "(u8, K)",
        ];
        for key in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; struct K {{ a: String, k: Option<&'static K> }}
                enum E {{ A, B(K) }} fn f(a: HashMap<{key}, u8>, b: HashSet<{key}>) {{}}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{key}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_key_that_shares_then_returns_the_part_with_its_line() {
        let cases = [
            ("fn f(\na: HashMap<Vec<u8>, u8>) {}", 2, "Vec"),
            ("fn f(\na: HashSet<Vec<u8>>) {}", 2, "Vec"),
            ("fn f(\na: HashSet<HashSet<u8>>) {}", 2, "HashSet"),
            ("fn f(\na: HashSet<(u8, K)>) {}", 2, "K"),
            ("fn f() {\nlet a: HashSet<K> = HashSet::new(); }", 2, "K"),
            ("fn f(\na: HashMap<&'static [u8], u8>) {}", 2, "[_]"),
            ("fn f(\na: HashMap<HashMap<u8, u8>, u8>) {}", 2, "HashMap"),
            ("fn f(\na: HashMap<K, u8>) {}", 2, "K"),
            ("fn f(\na: HashMap<Option<&'static K>, u8>) {}", 2, "K"),
            ("fn f(\na: HashMap<Result<u8, Vec<u8>>, u8>) {}", 2, "Vec"),
            ("struct A {\na: Vec<HashMap<K, u8>> }", 2, "K"),
            ("enum A { B(u8,\nHashMap<u8, HashMap<K, u8>>) }", 2, "K"),
            (
                "fn f(k: K) { let mut a = HashMap::new();\na.insert(k, 1u8); }",
                1,
                "K",
            ),
        ];
        for (source, line, name) in cases {
            let source = format!(
                "use std::collections::{{HashMap, HashSet}}; struct K {{ a: Vec<u8> }} {source}"
            );
            let construct = "key of a HashMap or HashSet";
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_type_without_derive_then_returns_its_name() {
        let cases = [
            ("a: &P", "let b = a.clone();", "clone of"),
            ("a: Vec<P>", "let b = a.clone();", "clone of"),
            (
                "a: Result<u8, HashMap<u8, P>>",
                "let b = a.clone();",
                "clone of",
            ),
            ("a: P", "let b = vec![a; 2];", "clone of"),
            ("a: Vec<P>", "a == vec![];", "equality of"),
            ("a: &[P]", "a == a;", "equality of"),
            ("a: Option<&P>", "a == None;", "equality of"),
            ("a: Result<P, u8>", "a == Err(1);", "equality of"),
        ];
        for (parameter, body, construct) in cases {
            let source = format!(
                "use std::collections::HashMap; struct P {{ a: u8 }} fn f({parameter}) {{ {body} }}"
            );
            let name = "P".to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 1, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{source}"
            );
        }
    }

    #[test]
    fn when_resolve_with_copies_that_need_no_derive_then_returns_program() {
        let cases = [("&[P]", "a.clone()"), ("Option<&'static P>", "a.clone()")];
        for (ty, value) in cases {
            let source = format!("struct P {{ a: u8 }} fn f(a: {ty}) -> {ty} {{ {value} }}");
            let program = resolve(&parse(0, &source).unwrap().items.into());
            assert!(program.is_ok(), "{ty}: {program:?}");
        }
    }

    #[test]
    fn when_resolve_with_unsupported_mutable_reference_then_returns_construct_with_its_line() {
        let to = "mutable reference to";
        let inside = "mutable reference inside";
        let cases = [
            ("fn f(a:\n&mut str) {}", to, "str"),
            ("fn f(a:\n&mut dyn T) {}", to, "dyn"),
            ("fn f(a:\nOption<&mut u8>) {}", inside, "Option"),
            ("fn f(a:\nVec<&mut u8>) {}", inside, "Vec"),
            ("fn f(a:\nResult<u8, &mut u8>) {}", inside, "Result"),
            ("fn f(a:\n(&mut u8, u8)) {}", inside, "(_, _)"),
            ("fn f(a:\n&(u8, &mut u8)) {}", inside, "(_, _)"),
            ("fn f(a:\n&mut &mut u8) {}", inside, "&mut"),
            ("fn f(a:\n&[&mut u8]) {}", inside, "&[_]"),
            ("fn f(a:\n&mut [&mut u8]) {}", inside, "&mut [_]"),
            ("fn f(a:\nG<&mut u8>) {}", inside, "G"),
            (
                "fn f() ->\nOption<&'static mut u8> { None }",
                inside,
                "Option",
            ),
            ("struct Q<'a> { a:\n&'a mut u8 }", inside, "a"),
            ("struct Q<'a>(u8,\n&'a mut u8);", inside, "1"),
            ("enum Q<'a> { A { a:\n&'a mut u8 } }", inside, "a"),
            (
                "impl From<\n&mut u8> for S { fn from(a: &mut u8) -> S { S } }",
                inside,
                "From",
            ),
            ("fn f(a: &mut u8) {\nlet b = Some(a); }", inside, "Some"),
            ("fn f(a: &mut u8) {\nlet b = (a, 1); }", inside, "(..)"),
            ("fn f(a: &mut u8) { let b;\nb = (a, 1); }", inside, "(..)"),
            ("fn f(a: &mut u8) {\nlet b = vec![a]; }", inside, "Vec"),
            ("fn f(a: &mut u8) {\ng(a); }", inside, "X"),
            (
                "fn f(a: &mut u8) { let mut b =\nNone; b = Some(a); }",
                inside,
                "None",
            ),
        ];
        for (item, construct, name) in cases {
            let source =
                format!("trait T {{}} struct S; struct G<X> {{ x: X }} fn g<X>(x: X) {{}} {item}");
            let name = name.to_string();
            let reason = Reason::Meaning { construct, name };
            let expected = Err(Error { line: 2, reason });
            assert_eq!(
                resolve(&parse(0, &source).unwrap().items.into()),
                expected,
                "{item}"
            );
        }
    }

    #[test]
    fn when_resolve_with_mutable_reference_then_returns_its_type() {
        let byte = Rc::new(Type::Integer(Integer::U8));
        let cases = [
            ("&mut u8", Type::Integer(Integer::U8)),
            ("&mut String", Type::String),
            ("&mut Vec<u8>", Type::Vec(Rc::clone(&byte))),
            ("&mut Option<u8>", Type::Option(Rc::clone(&byte))),
            ("&mut &u8", Type::Reference(byte)),
        ];
        for (ty, to) in cases {
            let source = format!("fn f<'a>(a: &'a mut u8, b: {ty}) -> &'a mut u8 {{ a }}");
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let found = &program.functions[0];
            let expected = Type::MutableReference(Rc::new(to));
            assert_eq!(found.locals[1].ty, expected, "{ty}");
            let of_byte = Type::MutableReference(Rc::new(Type::Integer(Integer::U8)));
            assert_eq!(found.result, Some(of_byte), "{ty}");
        }
    }
}
