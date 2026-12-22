use std::io::Error;
use std::path::PathBuf;

const SEED: u64 = 13;
const FUNCTIONS: usize = 2500;
const DEEPEST: u32 = 5;
const NAMES: [&str; 6] = ["a", "b", "c", "x", "value", "value2"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Type {
    Bool,
    U8,
    I8,
    I64,
}

impl Type {
    const ALL: [Type; 4] = [Type::Bool, Type::U8, Type::I8, Type::I64];
    const INTEGERS: [Type; 3] = [Type::U8, Type::I8, Type::I64];

    fn in_rust(self) -> &'static str {
        match self {
            Type::Bool => "bool",
            Type::U8 => "u8",
            Type::I8 => "i8",
            Type::I64 => "i64",
        }
    }

    fn in_go(self) -> &'static str {
        match self {
            Type::Bool => "bool",
            Type::U8 => "uint8",
            Type::I8 => "int8",
            Type::I64 => "int64",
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
        let scope = vec![("a", Type::U8), ("b", Type::I8), ("c", Type::Bool)];
        let body = self.body(result, Literals::TypedByContext, &scope, DEEPEST);
        let result = result.in_rust();
        format!("pub fn f{number}(a: u8, b: i8, c: bool) -> {result} {{\n    {body}\n}}\n")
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
        match (self.below(16), ty) {
            (0..=2, _) => self.leaf(ty, literals, scope),
            (3..=6, _) => {
                self.calls += 1;
                let (name, call) = (ty.in_rust(), self.calls);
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
                let name = ty.in_rust();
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
            (13, Type::I8 | Type::I64) => {
                format!("-{}", self.expr(ty, literals, scope, depth))
            }
            (_, Type::Bool) => {
                let left = self.expr(ty, typed, scope, depth);
                let operator = self.one_of(&["&&", "&&", "||", "||", "=="]);
                let right = self.expr(ty, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
            (_, Type::U8 | Type::I8 | Type::I64) => {
                let left = self.expr(ty, literals, scope, depth);
                let operator = self.one_of(&["+", "-", "*", "/", "%"]);
                let right = self.expr(ty, typed, scope, depth);
                format!("({left} {operator} {right})")
            }
        }
    }

    fn leaf(&mut self, ty: Type, literals: Literals, scope: &Scope) -> String {
        let innermost = NAMES.iter().filter_map(|name| {
            let mut declared = scope.iter().rev();
            declared.find(|(other, _)| other == name)
        });
        let variables = innermost.filter(|(_, other)| *other == ty);
        let variables: Vec<&str> = variables.map(|(name, _)| *name).collect();
        if !variables.is_empty() && self.below(4) > 0 {
            return self.one_of(&variables).to_string();
        }
        let suffix = match literals {
            Literals::WithSuffix => ty.in_rust(),
            Literals::TypedByContext => "",
        };
        match ty {
            Type::Bool => self.one_of(&["true", "false"]).to_string(),
            Type::U8 => format!("{}{suffix}", self.one_of(&[0, 1, 2, 3, 100])),
            Type::I8 | Type::I64 => {
                format!("{}{suffix}", self.one_of(&[-128, -2, -1, 0, 1, 2, 3, 100]))
            }
        }
    }
}

fn main() -> Result<(), Error> {
    let directory = std::env::args_os().nth(1).map(PathBuf::from);
    let directory = directory.ok_or(Error::other("usage: random_programs <directory>"))?;

    let known = Type::ALL.map(|ty| {
        let ty = ty.in_rust();
        format!(
            "fn trace_{ty}(call: u16, traced: {ty}) -> {ty} {{\n    traced\n}}\n\
             fn choose_{ty}(which: bool, first: {ty}, second: {ty}) -> {ty} {{\n    \
             if which {{ first }} else {{ second }}\n}}\n"
        )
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
