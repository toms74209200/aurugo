use std::io::Error;
use std::path::PathBuf;

const SEED: u64 = 13;
const FUNCTIONS: usize = 2500;
const DEEPEST: u32 = 5;
const STRUCTS: usize = 6;
const FIELDS: [&str; 7] = ["a", "value", "r#type", "x_y", "len", "d", "string"];
const NAMES: [&str; 9] = ["a", "b", "c", "d", "x", "value", "value2", "len", "string"];

const TEXTS: [&str; 10] = [
    r#""""#,
    r#""a""#,
    r#""ab""#,
    r#""B""#,
    r#""é""#,
    r#""e\u{301}""#,
    r#""値 \"\\\t'""#,
    r##"r#"a\n"b""#"##,
    r#""\u{ffff}""#,
    r#""\u{1_F600}\
        ""#,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Type {
    Bool,
    U8,
    I8,
    I64,
    Usize,
    Str,
    String,
    Struct(usize),
}

impl Type {
    const BASIC: [Type; 7] = [
        Type::Bool,
        Type::U8,
        Type::I8,
        Type::I64,
        Type::Usize,
        Type::Str,
        Type::String,
    ];
    const INTEGERS: [Type; 4] = [Type::U8, Type::I8, Type::I64, Type::Usize];

    fn all() -> Vec<Type> {
        let structs = (0..STRUCTS).map(Type::Struct);
        Type::BASIC.into_iter().chain(structs).collect()
    }

    fn in_rust(self) -> String {
        match self {
            Type::Bool => "bool".to_string(),
            Type::U8 => "u8".to_string(),
            Type::I8 => "i8".to_string(),
            Type::I64 => "i64".to_string(),
            Type::Usize => "usize".to_string(),
            Type::Str => "&'static str".to_string(),
            Type::String => "String".to_string(),
            Type::Struct(id) => format!("S{id}"),
        }
    }

    fn in_go(self) -> String {
        match self {
            Type::Bool => "bool".to_string(),
            Type::U8 => "uint8".to_string(),
            Type::I8 => "int8".to_string(),
            Type::I64 => "int64".to_string(),
            Type::Usize => "uint".to_string(),
            Type::Str | Type::String => "string".to_string(),
            Type::Struct(id) => format!("sample.S{id}"),
        }
    }

    fn in_names(self) -> String {
        match self {
            Type::Str => "str".to_string(),
            Type::String => "owned".to_string(),
            Type::Struct(id) => format!("s{id}"),
            _ => self.in_rust(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Literals {
    WithSuffix,
    TypedByContext,
}

type Scope = Vec<(&'static str, Type)>;

type Fields = Vec<(&'static str, Type)>;

struct Generator {
    structs: Vec<Fields>,
    state: u64,
    calls: usize,
}

impl Generator {
    fn below(&mut self, limit: usize) -> usize {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mixed = (self.state ^ (self.state >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((mixed ^ (mixed >> 31)) % limit as u64) as usize
    }

    fn one_of<T: Copy>(&mut self, choices: &[T]) -> T {
        choices[self.below(choices.len())]
    }

    fn shuffled<T: Copy>(&mut self, items: &[T]) -> Vec<T> {
        let start = (Vec::new(), items.to_vec());
        let (shuffled, _) = items.iter().fold(start, |(mut shuffled, mut left), _| {
            shuffled.push(left.swap_remove(self.below(left.len())));
            (shuffled, left)
        });
        shuffled
    }

    fn structure(&mut self, id: usize) -> Fields {
        let inner = (0..id / 2).map(Type::Struct);
        let types: Vec<Type> = Type::BASIC
            .into_iter()
            .chain(inner.clone())
            .chain(inner)
            .collect();
        let names = self.shuffled(&FIELDS);
        let count = 2 + self.below(3);
        let fields = names.into_iter().take(count);
        fields.map(|name| (name, self.one_of(&types))).collect()
    }

    fn is_copy(&self, ty: Type) -> bool {
        match ty {
            Type::String => false,
            Type::Struct(id) => self.structs[id].iter().all(|(_, ty)| self.is_copy(*ty)),
            _ => true,
        }
    }

    fn copied(&self, ty: Type, place: &str) -> String {
        match ty {
            Type::String => format!("{place}.to_string()"),
            Type::Struct(id) if !self.is_copy(ty) => {
                let fields = self.structs[id].iter().map(|(name, ty)| {
                    format!("{name}: {}", self.copied(*ty, &format!("{place}.{name}")))
                });
                format!("S{id} {{ {} }}", fields.collect::<Vec<_>>().join(", "))
            }
            _ => place.to_string(),
        }
    }

    fn literal(&mut self, id: usize, scope: &Scope, depth: u32) -> String {
        let fields = self.structs[id].clone();
        let fields = self.shuffled(&fields).into_iter().map(|(name, ty)| {
            if self.is_copy(ty) && variables(scope, ty).contains(&name) {
                return name.to_string();
            }
            let value = self.expr(ty, Literals::TypedByContext, scope, depth);
            format!("{name}: {value}")
        });
        format!("S{id} {{ {} }}", fields.collect::<Vec<_>>().join(", "))
    }

    fn field(&mut self, ty: Type, scope: &Scope, depth: u32) -> Option<String> {
        let structs = self.structs.iter().enumerate();
        let places = structs.flat_map(|(id, fields)| fields.iter().map(move |field| (id, field)));
        let places: Vec<(usize, &str)> = places
            .filter(|(_, (_, other))| *other == ty)
            .map(|(id, (name, _))| (id, *name))
            .collect();
        if places.is_empty() {
            return None;
        }
        let (id, name) = self.one_of(&places);
        let variables = variables(scope, Type::Struct(id));
        if !variables.is_empty() && self.below(2) == 0 {
            let place = format!("{}.{name}", self.one_of(&variables));
            return Some(self.copied(ty, &place));
        }
        let from = self.expr(Type::Struct(id), Literals::TypedByContext, scope, depth);
        Some(match self.below(3) {
            0 if self.is_copy(ty) => format!("(&{from}).{name}"),
            1 => format!("read_s{id}_{}(&{from})", name.trim_start_matches("r#")),
            _ => format!("({from}).{name}"),
        })
    }

    fn comparison_of_structs(&mut self, scope: &Scope, depth: u32) -> String {
        let ty = Type::Struct(self.below(STRUCTS));
        let [left, right] = [(); 2].map(|()| self.expr(ty, Literals::TypedByContext, scope, depth));
        let operator = self.one_of(&["==", "!="]);
        match self.below(3) {
            0 => format!("(&{left} {operator} &{right})"),
            1 => format!("same_{}(&{left}, &{right})", ty.in_names()),
            _ => format!("({left} {operator} {right})"),
        }
    }

    fn function(&mut self, number: usize) -> String {
        self.calls = 0;
        let types = Type::all();
        let result = types[number % types.len()];
        let scope = vec![
            ("a", Type::U8),
            ("b", Type::I8),
            ("c", Type::Bool),
            ("d", Type::Str),
        ];
        let body = self.body(result, Literals::TypedByContext, &scope, DEEPEST);
        let result = result.in_rust();
        let parameters = "a: u8, b: i8, c: bool, d: &'static str";
        format!("pub fn f{number}({parameters}) -> {result} {{\n    {body}\n}}\n")
    }

    fn body(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let start = (String::new(), scope.clone());
        let (lets, scope) = (0..self.below(3)).fold(start, |(lets, scope), _| {
            let name = self.one_of(&NAMES);
            let ty = self.one_of(&Type::all());
            let (annotation, literals) = match self.below(2) {
                0 => (String::new(), Literals::WithSuffix),
                _ => (format!(": {}", ty.in_rust()), Literals::TypedByContext),
            };
            let init = self.expr(ty, literals, &scope, depth);
            let scope = scope.into_iter().chain([(name, ty)]).collect();
            (format!("{lets}let {name}{annotation} = {init}; "), scope)
        });
        let value = self.expr(ty, literals, &scope, depth);
        format!("{lets}{value}")
    }

    fn expr(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let Some(depth) = depth.checked_sub(1) else {
            return self.leaf(ty, literals, scope);
        };
        let typed = Literals::TypedByContext;
        let choice = self.below(21);
        if let 18 | 19 = choice
            && let Some(field) = self.field(ty, scope, depth)
        {
            return field;
        }
        match (choice, ty) {
            (0..=2, _) => self.leaf(ty, literals, scope),
            (3..=6, _) => {
                self.calls += 1;
                let (name, call) = (ty.in_names(), self.calls);
                let argument = self.expr(ty, typed, scope, depth);
                format!("trace_{name}({call}, {argument})")
            }
            (7..=8, _) => format!("{{ {} }}", self.body(ty, literals, scope, depth)),
            (9..=11, _) => {
                let condition = self.expr(Type::Bool, typed, scope, depth);
                let then = self.body(ty, literals, scope, depth);
                let otherwise = self.body(ty, typed, scope, depth);
                format!("if {condition} {{ {then} }} else {{ {otherwise} }}")
            }
            (12, _) => {
                let name = ty.in_names();
                let which = self.expr(Type::Bool, typed, scope, depth);
                let first = self.expr(ty, typed, scope, depth);
                let second = self.expr(ty, typed, scope, depth);
                format!("choose_{name}({which}, {first}, {second})")
            }
            (13.., Type::Str) => self.leaf(ty, literals, scope),
            (13.., Type::Struct(id)) => self.literal(id, scope, depth),
            (20, Type::Bool) => self.comparison_of_structs(scope, depth),
            (13, Type::Bool) => format!("!{}", self.expr(ty, typed, scope, depth)),
            (14, Type::Bool) => {
                let operand = self.one_of(&Type::INTEGERS);
                let left = self.expr(operand, Literals::WithSuffix, scope, depth);
                let operator = self.one_of(&["==", "!=", "<", "<=", ">", ">="]);
                let right = self.expr(operand, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
            (13.., Type::String) => {
                format!("{}.to_string()", self.text(scope, depth))
            }
            (15, Type::Bool) => self.comparison_of_text(scope, depth),
            (16, Type::Bool) => format!("{}.is_empty()", self.text(scope, depth)),
            (14.., Type::Usize) => format!("{}.len()", self.text(scope, depth)),
            (13, Type::I8 | Type::I64) => {
                format!("-{}", self.expr(ty, literals, scope, depth))
            }
            (_, Type::Bool) => {
                let left = self.expr(ty, typed, scope, depth);
                let operator = self.one_of(&["&&", "&&", "||", "||", "=="]);
                let right = self.expr(ty, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
            (_, Type::U8 | Type::I8 | Type::I64 | Type::Usize) => {
                let left = self.expr(ty, literals, scope, depth);
                let operator = self.one_of(&["+", "-", "*", "/", "%"]);
                let right = self.expr(ty, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
        }
    }

    fn text(&mut self, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let strings = variables(scope, Type::String);
        match self.below(4) {
            0 | 1 if !strings.is_empty() => {
                let borrow = self.one_of(&["", "&"]);
                format!("({borrow}{})", self.one_of(&strings))
            }
            0 | 1 => format!("({})", self.expr(Type::Str, typed, scope, depth)),
            2 => format!("({})", self.expr(Type::String, typed, scope, depth)),
            _ => format!("(&{})", self.expr(Type::String, typed, scope, depth)),
        }
    }

    fn comparison_of_text(&mut self, scope: &Scope, depth: u32) -> String {
        let typed = Literals::TypedByContext;
        let str = self.expr(Type::Str, typed, scope, depth);
        let string = self.expr(Type::String, typed, scope, depth);
        let any = self.text(scope, depth);
        match self.below(4) {
            0 => format!("(({str}) == {any})"),
            1 => format!("({any} != ({str}))"),
            2 => {
                let operator = self.one_of(&["==", "<", "<=", ">", ">="]);
                format!("(({str}) {operator} &({string}))")
            }
            _ => {
                let operator = self.one_of(&["!=", "<", "<=", ">", ">="]);
                format!("(({string}) {operator} ({str}).to_string())")
            }
        }
    }

    fn leaf(&mut self, ty: Type, literals: Literals, scope: &Scope) -> String {
        let variables = variables(scope, ty);
        if !variables.is_empty() && self.below(4) > 0 {
            let variable = self.one_of(&variables);
            return self.copied(ty, variable);
        }
        let suffix = match literals {
            Literals::WithSuffix => ty.in_rust(),
            Literals::TypedByContext => String::new(),
        };
        match ty {
            Type::Bool => self.one_of(&["true", "false"]).to_string(),
            Type::Str => self.one_of(&TEXTS).to_string(),
            Type::String => format!("{}.to_string()", self.one_of(&TEXTS)),
            Type::Struct(id) => self.literal(id, scope, 0),
            Type::U8 | Type::Usize => format!("{}{suffix}", self.one_of(&[0, 1, 2, 3, 100])),
            Type::I8 | Type::I64 => {
                format!("{}{suffix}", self.one_of(&[-128, -2, -1, 0, 1, 2, 3, 100]))
            }
        }
    }
}

fn variables(scope: &Scope, ty: Type) -> Vec<&'static str> {
    let innermost = NAMES.iter().filter_map(|name| {
        let mut declared = scope.iter().rev();
        declared.find(|(other, _)| other == name)
    });
    let of_type = innermost.filter(|(_, other)| *other == ty);
    of_type.map(|(name, _)| *name).collect()
}

fn main() -> Result<(), Error> {
    let directory = std::env::args_os().nth(1).map(PathBuf::from);
    let directory = directory.ok_or(Error::other("usage: random_programs <directory>"))?;

    let types = Type::all();
    let known = types.iter().map(|ty| {
        let (name, written) = (ty.in_names(), ty.in_rust());
        format!(
            "fn trace_{name}(call: u16, traced: {written}) -> {written} {{\n    traced\n}}\n\
             fn choose_{name}(which: bool, first: {written}, second: {written}) -> {written} {{\n    \
             if which {{ first }} else {{ second }}\n}}\n"
        )
    });
    let mut generator = Generator {
        structs: vec![],
        state: SEED,
        calls: 0,
    };
    for id in 0..STRUCTS {
        let structure = generator.structure(id);
        generator.structs.push(structure);
    }
    let random: String = (0..FUNCTIONS)
        .map(|number| generator.function(number))
        .collect();
    let reads = (0..STRUCTS).map(|id| {
        let equal = format!(
            "fn same_s{id}(first: &S{id}, second: &S{id}) -> bool {{\n    first == second\n}}\n"
        );
        let reads = generator.structs[id].iter().map(|(name, ty)| {
            let value = generator.copied(*ty, &format!("from.{name}"));
            let (name, ty) = (name.trim_start_matches("r#"), ty.in_rust());
            format!("fn read_s{id}_{name}(from: &S{id}) -> {ty} {{\n    {value}\n}}\n")
        });
        equal + &reads.collect::<String>()
    });
    let reads: String = reads.collect();
    let structs = (0..STRUCTS).rev().map(|id| {
        let copy = match generator.is_copy(Type::Struct(id)) {
            true => "Clone, Copy, ",
            false => "",
        };
        let fields = generator.structs[id]
            .iter()
            .zip(["", "pub ", "pub(crate) "].iter().cycle());
        let fields = fields
            .map(|((name, ty), visibility)| format!("    {visibility}{name}: {},\n", ty.in_rust()));
        let fields: String = fields.collect();
        format!("#[derive({copy}Debug, PartialEq)]\npub struct S{id} {{\n{fields}}}\n")
    });
    let structs: String = structs.collect();
    let sample = known.collect::<String>() + &random + &structs + &reads;
    std::fs::write(directory.join("sample.rs"), sample)?;

    let shown = (0..STRUCTS).map(|id| {
        let fields = &generator.structs[id];
        let holes = vec!["{}"; fields.len()].join(" ");
        let values = fields.iter().map(|(name, _)| format!(", self.{name}"));
        let values: String = values.collect();
        format!(
            "impl std::fmt::Display for S{id} {{\n    \
             fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {{\n        \
             write!(f, \"{{{{{holes}}}}}\"{values})\n    }}\n}}\n"
        )
    });
    std::fs::write(directory.join("shown.rs"), shown.collect::<String>())?;

    let numbers = |index| (index..FUNCTIONS).step_by(types.len());
    let in_rust = (0..types.len()).map(|index| {
        let functions =
            numbers(index).map(|number| format!("        ({number}, sample::f{number}),\n"));
        format!("    show(&[\n{}    ]);\n", functions.collect::<String>())
    });
    let in_rust: String = in_rust.collect();
    let in_rust = format!("use crate::{{sample, show}};\n\npub fn run() {{\n{in_rust}}}\n");
    std::fs::write(directory.join("calls.rs"), in_rust)?;

    let in_go = types.iter().enumerate().map(|(index, ty)| {
        let functions =
            numbers(index).map(|number| format!("\t\t{{{number}, sample.F{number}}},\n"));
        let functions: String = functions.collect();
        format!("\tshow([]function[{}]{{\n{functions}\t}})\n", ty.in_go())
    });
    let in_go: String = in_go.collect();
    let in_go = format!("package main\n\nimport \"fixture/sample\"\n\nfunc run() {{\n{in_go}}}\n");
    std::fs::write(directory.join("calls.go"), in_go)
}
