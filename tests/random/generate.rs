use std::io::Error;
use std::path::PathBuf;

const SEED: u64 = 13;
const FUNCTIONS: usize = 2500;
const DEEPEST: u32 = 5;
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
}

impl Type {
    const ALL: [Type; 7] = [
        Type::Bool,
        Type::U8,
        Type::I8,
        Type::I64,
        Type::Usize,
        Type::Str,
        Type::String,
    ];
    const INTEGERS: [Type; 4] = [Type::U8, Type::I8, Type::I64, Type::Usize];

    fn in_rust(self) -> &'static str {
        match self {
            Type::Bool => "bool",
            Type::U8 => "u8",
            Type::I8 => "i8",
            Type::I64 => "i64",
            Type::Usize => "usize",
            Type::Str => "&str",
            Type::String => "String",
        }
    }

    fn in_go(self) -> &'static str {
        match self {
            Type::Bool => "bool",
            Type::U8 => "uint8",
            Type::I8 => "int8",
            Type::I64 => "int64",
            Type::Usize => "uint",
            Type::Str | Type::String => "string",
        }
    }

    fn in_names(self) -> &'static str {
        match self {
            Type::Str => "str",
            Type::String => "owned",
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

struct Generator {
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

    fn function(&mut self, number: usize) -> String {
        self.calls = 0;
        let result = Type::ALL[number % Type::ALL.len()];
        let scope = vec![
            ("a", Type::U8),
            ("b", Type::I8),
            ("c", Type::Bool),
            ("d", Type::Str),
        ];
        let body = self.body(result, Literals::TypedByContext, &scope, DEEPEST);
        let result = result.in_rust();
        format!("pub fn f{number}(a: u8, b: i8, c: bool, d: &str) -> {result} {{\n    {body}\n}}\n")
    }

    fn body(&mut self, ty: Type, literals: Literals, scope: &Scope, depth: u32) -> String {
        let start = (String::new(), scope.clone());
        let (lets, scope) = (0..self.below(3)).fold(start, |(lets, scope), _| {
            let name = self.one_of(&NAMES);
            let ty = self.one_of(&Type::ALL);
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
        match (self.below(18), ty) {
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
            (12.., Type::Str) => self.leaf(ty, literals, scope),
            (12, _) => {
                let name = ty.in_names();
                let which = self.expr(Type::Bool, typed, scope, depth);
                let first = self.expr(ty, typed, scope, depth);
                let second = self.expr(ty, typed, scope, depth);
                format!("choose_{name}({which}, {first}, {second})")
            }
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
            return match ty {
                Type::String => format!("{variable}.to_string()"),
                _ => variable.to_string(),
            };
        }
        let suffix = match literals {
            Literals::WithSuffix => ty.in_rust(),
            Literals::TypedByContext => "",
        };
        match ty {
            Type::Bool => self.one_of(&["true", "false"]).to_string(),
            Type::Str => self.one_of(&TEXTS).to_string(),
            Type::String => format!("{}.to_string()", self.one_of(&TEXTS)),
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

    let known = Type::ALL.map(|ty| {
        let (name, written) = (ty.in_names(), ty.in_rust());
        let trace = format!(
            "fn trace_{name}(call: u16, traced: {written}) -> {written} {{\n    traced\n}}\n"
        );
        let choose = format!(
            "fn choose_{name}(which: bool, first: {written}, second: {written}) -> {written} {{\n    \
             if which {{ first }} else {{ second }}\n}}\n"
        );
        match ty {
            Type::Str => trace,
            _ => trace + &choose,
        }
    });
    let mut generator = Generator {
        state: SEED,
        calls: 0,
    };
    let random = (0..FUNCTIONS).map(|number| generator.function(number));
    let sample: String = known.into_iter().chain(random).collect();
    std::fs::write(directory.join("sample.rs"), sample)?;

    let numbers =
        |ty| (0..FUNCTIONS).filter(move |number| Type::ALL[number % Type::ALL.len()] == ty);
    let in_rust = Type::ALL.map(|ty| {
        let functions =
            numbers(ty).map(|number| format!("        ({number}, sample::f{number}),\n"));
        format!("    show(&[\n{}    ]);\n", functions.collect::<String>())
    });
    let in_rust = in_rust.concat();
    let in_rust = format!("use crate::{{sample, show}};\n\npub fn run() {{\n{in_rust}}}\n");
    std::fs::write(directory.join("calls.rs"), in_rust)?;

    let in_go = Type::ALL.map(|ty| {
        let functions = numbers(ty).map(|number| format!("\t\t{{{number}, sample.F{number}}},\n"));
        let functions: String = functions.collect();
        format!("\tshow([]function[{}]{{\n{functions}\t}})\n", ty.in_go())
    });
    let in_go = in_go.concat();
    let in_go = format!("package main\n\nimport \"fixture/sample\"\n\nfunc run() {{\n{in_go}}}\n");
    std::fs::write(directory.join("calls.go"), in_go)
}
