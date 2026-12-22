use crate::contract::*;
use crate::gotype::GoType;
use crate::observe;

#[derive(Clone, PartialEq)]
pub(crate) enum Observable {
    Scalar(observe::Scalar),
    Enum(String),
    Displayed(String),
    Result(Box<Observable>),
}

pub(crate) fn observable(ty: &GoType, program: &Program) -> Option<Observable> {
    if let Some(s) = observe::scalar(ty) {
        return Some(Observable::Scalar(s));
    }
    if let GoType::Interface(go_name) = ty {
        let en = program.enums.iter().find(|e| &e.go_name == go_name)?;
        if observe::observable_enum(en) {
            return Some(Observable::Enum(go_name.clone()));
        }
        if program.display_method(&en.rust_name) == Some("String") {
            return Some(Observable::Displayed(go_name.clone()));
        }
    }
    None
}

fn generator(o: &Observable) -> Option<&'static str> {
    match o {
        Observable::Result(_) | Observable::Displayed(_) => None,
        Observable::Scalar(observe::Scalar::Str) => Some("gen_string(&mut seed)"),
        Observable::Scalar(observe::Scalar::OptStr) => Some("gen_opt_string(&mut seed)"),
        Observable::Scalar(observe::Scalar::Bool) => Some("gen_bool(&mut seed)"),
        Observable::Scalar(observe::Scalar::Int) => Some("gen_int(&mut seed)"),
        Observable::Scalar(observe::Scalar::StrSlice) => Some("gen_string_vec(&mut seed)"),
        Observable::Scalar(observe::Scalar::StrMap) => Some("gen_string_map(&mut seed)"),
        Observable::Enum(_) => None,
    }
}

fn adapter(rust_ty: &str, var: &str) -> Option<String> {
    Some(match rust_ty {
        "&str" | "&String" | "&HashMap<String,String>" | "&[String]" | "&Vec<String>" => {
            format!("&{var}")
        }
        "String" | "Vec<String>" | "HashMap<String,String>" => format!("{var}.clone()"),
        "&Path" | "&std::path::Path" => format!("Path::new(&{var})"),
        "PathBuf" | "std::path::PathBuf" => format!("PathBuf::from(&{var})"),
        "Option<&str>" => format!("{var}.as_deref()"),
        "Option<String>" => format!("{var}.clone()"),
        "bool" | "usize" | "u64" => var.to_string(),
        _ => return None,
    })
}

fn go_type(o: &Observable) -> &'static str {
    match o {
        Observable::Result(_) | Observable::Displayed(_) => "string",
        Observable::Scalar(observe::Scalar::Str) => "string",
        Observable::Scalar(observe::Scalar::OptStr) => "*string",
        Observable::Scalar(observe::Scalar::Bool) => "bool",
        Observable::Scalar(observe::Scalar::Int) => "int",
        Observable::Scalar(observe::Scalar::StrSlice) => "[]string",
        Observable::Scalar(observe::Scalar::StrMap) => "map[string]string",
        Observable::Enum(_) => "string",
    }
}

fn literal(o: &Observable, var: &str, program: &Program) -> String {
    match o {
        Observable::Result(_) => format!("go_str(&{var})"),
        Observable::Displayed(_) => format!("go_str(&{var}.to_string())"),
        Observable::Scalar(observe::Scalar::Str) => format!("go_str(&{var})"),
        Observable::Scalar(observe::Scalar::OptStr) => format!("go_opt_str(&{var})"),
        Observable::Scalar(observe::Scalar::Bool) | Observable::Scalar(observe::Scalar::Int) => {
            format!("{var}.to_string()")
        }
        Observable::Scalar(observe::Scalar::StrSlice) => format!("go_str_slice(&{var})"),
        Observable::Scalar(observe::Scalar::StrMap) => format!("go_str_map(&{var})"),
        Observable::Enum(go_name) => {
            let en = program.enums.iter().find(|e| &e.go_name == go_name);
            match en {
                Some(en) => format!("go_str(&{}(&{var}))", observe::rust_fn_name(en)),
                None => format!("go_str(&{var})"),
            }
        }
    }
}

fn comparison(o: &Observable) -> &'static str {
    match o {
        Observable::Result(_) | Observable::Displayed(_) => "plain",
        Observable::Scalar(observe::Scalar::OptStr) => "optstr",
        Observable::Scalar(observe::Scalar::StrSlice)
        | Observable::Scalar(observe::Scalar::StrMap) => "deep",
        _ => "plain",
    }
}

pub(crate) struct Covered {
    pub(crate) rust_path: String,
    pub(crate) enum_paths: Vec<(String, String)>,
    pub(crate) sig: FnSig,
    pub(crate) params: Vec<Observable>,
    pub(crate) ret: Observable,
}

pub(crate) struct Skipped {
    pub(crate) rust_name: String,
    pub(crate) reason: String,
}

pub(crate) fn classify(
    program: &Program,
    rust_paths: &[(String, String)],
    type_paths: &[(String, String)],
) -> (Vec<Covered>, Vec<Skipped>) {
    let mut covered = Vec::new();
    let mut skipped = Vec::new();
    let mut names: Vec<&String> = program.fns.keys().collect();
    names.sort();
    for name in names {
        let sig = &program.fns[name];
        let rust_path = match rust_paths.iter().find(|(n, _)| n == name) {
            Some((_, p)) => p.clone(),
            None => {
                skipped.push(Skipped {
                    rust_name: sig.rust_name.clone(),
                    reason: "not reachable as a public path".to_string(),
                });
                continue;
            }
        };
        let ret = match sig.ret.as_ref().and_then(|t| observable(t, program)) {
            Some(o) if sig.returns_error => Observable::Result(Box::new(o)),
            Some(o) => o,
            None => {
                skipped.push(Skipped {
                    rust_name: sig.rust_name.clone(),
                    reason: match &sig.ret {
                        Some(t) => {
                            format!("no common rendering for return type {}", t.render())
                        }
                        None => "no return value".to_string(),
                    },
                });
                continue;
            }
        };
        let mut params = Vec::new();
        let mut blocker = None;
        for (i, ty) in sig.params.iter().enumerate() {
            let rust_ty = sig.rust_params.get(i).cloned().unwrap_or_default();
            match observable(ty, program) {
                Some(Observable::Enum(_)) => {
                    blocker = Some(format!("parameter {i} is a domain enum"));
                    break;
                }
                Some(o) if adapter(&rust_ty, "v").is_some() => params.push(o),
                Some(_) => {
                    blocker = Some(format!(
                        "parameter {i} of Rust type {rust_ty} is not adaptable"
                    ));
                    break;
                }
                None => {
                    blocker = Some(format!(
                        "no common rendering for parameter {i} of type {}",
                        ty.render()
                    ));
                    break;
                }
            }
        }
        match blocker {
            Some(reason) => skipped.push(Skipped {
                rust_name: sig.rust_name.clone(),
                reason,
            }),
            None => {
                let mut enum_paths = Vec::new();
                let enum_ret = match &ret {
                    Observable::Enum(n) => Some(n.clone()),
                    Observable::Result(p) => match p.as_ref() {
                        Observable::Enum(n) => Some(n.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                if let Some(go_name) = &enum_ret {
                    let en = program.enums.iter().find(|e| &e.go_name == go_name);
                    let path = en.and_then(|e| {
                        type_paths
                            .iter()
                            .find(|(n, _)| n == &e.rust_name)
                            .map(|(_, p)| p.clone())
                    });
                    match path {
                        Some(p) => enum_paths.push((go_name.clone(), p)),
                        None => {
                            skipped.push(Skipped {
                                rust_name: sig.rust_name.clone(),
                                reason: format!("enum {go_name} is not reachable as a public path"),
                            });
                            continue;
                        }
                    }
                }
                covered.push(Covered {
                    rust_path,
                    enum_paths,
                    sig: sig.clone(),
                    params,
                    ret,
                })
            }
        }
    }
    (covered, skipped)
}

const PRELUDE: &str = r###"#![allow(dead_code)]
use std::collections::HashMap;
use std::path::Path;
#[allow(unused_imports)]
use std::path::PathBuf;

fn next(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 33
}

const ALPHABET: &[&str] = &[];

const JOINERS: &[&str] = &[":", "/", "", "=", ",", " "];

fn word(seed: &mut u64) -> &'static str {
    ALPHABET[(next(seed) as usize) % ALPHABET.len()]
}

fn gen_string(seed: &mut u64) -> String {
    match next(seed) % 10 {
        0..=3 => word(seed).to_string(),
        4..=6 => {
            let a = word(seed);
            let j = JOINERS[(next(seed) as usize) % JOINERS.len()];
            let b = word(seed);
            format!("{a}{j}{b}")
        }
        _ => {
            let n = (next(seed) % 6) as usize;
            let mut s = String::new();
            for _ in 0..n {
                s.push_str(word(seed));
            }
            s
        }
    }
}

fn gen_opt_string(seed: &mut u64) -> Option<String> {
    if next(seed) % 4 == 0 {
        None
    } else {
        Some(gen_string(seed))
    }
}

fn gen_bool(seed: &mut u64) -> bool {
    next(seed) % 2 == 0
}

fn gen_int(seed: &mut u64) -> usize {
    (next(seed) % 8) as usize
}

fn gen_string_vec(seed: &mut u64) -> Vec<String> {
    let n = (next(seed) % 4) as usize;
    (0..n).map(|_| gen_string(seed)).collect()
}

fn gen_string_map(seed: &mut u64) -> HashMap<String, String> {
    let n = (next(seed) % 3) as usize;
    let mut m = HashMap::new();
    for _ in 0..n {
        m.insert(gen_string(seed), gen_string(seed));
    }
    m
}

fn go_str(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn go_opt_str(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("fidPtr({})", go_str(s)),
        None => "nil".to_string(),
    }
}

fn go_str_slice(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|s| go_str(s)).collect();
    format!("[]string{{{}}}", items.join(", "))
}

fn go_str_map(v: &HashMap<String, String>) -> String {
    let mut keys: Vec<&String> = v.keys().collect();
    keys.sort();
    let items: Vec<String> = keys
        .iter()
        .map(|k| format!("{}: {}", go_str(k), go_str(&v[*k])))
        .collect();
    format!("map[string]string{{{}}}", items.join(", "))
}

fn header(needs_reflect: bool, needs_observe: bool) {
    println!("//go:build small");
    println!();
    println!("package devcontainer");
    println!();
    println!("import (");
    if needs_observe {
        println!("\t\"fmt\"");
    }
    if needs_reflect {
        println!("\t\"reflect\"");
    }
    if needs_observe {
        println!("\t\"sort\"");
        println!("\t\"strings\"");
    }
    println!("\t\"testing\"");
    println!(")");
    println!();
    println!("func fidPtr(s string) *string {{ return &s }}");
    println!();
    println!("func fidEq(a, b *string) bool {{");
    println!("\tif a == nil || b == nil {{");
    println!("\t\treturn a == b");
    println!("\t}}");
    println!("\treturn *a == *b");
    println!("}}");
    println!();
}

fn emit_test(
    go_name: &str,
    fields: &[String],
    want_ty: &str,
    cmp: &str,
    observe: &str,
    rows: &[(String, String)],
) {
    let decls: Vec<String> = fields
        .iter()
        .enumerate()
        .map(|(i, t)| format!("a{i} {t}"))
        .collect();
    let args: Vec<String> = (0..fields.len()).map(|i| format!("c.a{i}")).collect();
    println!("func TestFidelity{}(t *testing.T) {{", go_name);
    println!(
        "\tcases := []struct {{ {}; want {} }}{{",
        decls.join("; "),
        want_ty
    );
    for (args, want) in rows {
        println!("\t\t{{{}, {}}},", args, want);
    }
    println!("\t}}");
    let outcomes: Vec<String> = rows.iter().map(|(_, w)| w.clone()).collect();
    let mut distinct: Vec<&String> = Vec::new();
    for o in &outcomes {
        if !distinct.contains(&o) {
            distinct.push(o);
        }
    }
    if observe.is_empty() {
        eprintln!(
            "  {}: {} case(s), {} distinct outcome(s)",
            go_name,
            rows.len(),
            distinct.len()
        );
    } else {
        let mut shapes: HashMap<String, usize> = HashMap::new();
        for o in &outcomes {
            let shape = o.trim_matches('"').split('(').next().unwrap_or("").to_string();
            *shapes.entry(shape).or_insert(0) += 1;
        }
        let mut counts: Vec<(String, usize)> = shapes.into_iter().collect();
        counts.sort_by(|a, b| b.1.cmp(&a.1));
        let summary: Vec<String> = counts
            .iter()
            .map(|(k, n)| format!("{k}={n}"))
            .collect();
        eprintln!(
            "  {}: {} case(s), variants {}",
            go_name,
            rows.len(),
            summary.join(" ")
        );
    }
    if distinct.len() == 1 && rows.len() > 1 {
        eprintln!(
            "  {}: every case produced the same outcome; the inputs do not reach the logic",
            go_name
        );
    }
    println!("\tif len(cases) == 0 {{");
    println!("\t\tt.Fatal(\"no cases generated: this test would pass vacuously\")");
    println!("\t}}");
    println!("\tfor i, c := range cases {{");
    if observe == "!display" {
        println!("\t\tgot := {}({}).String()", go_name, args.join(", "));
    } else if let Some(inner) = observe.strip_prefix("!result:") {
        println!("\t\tvalue, err := {}({})", go_name, args.join(", "));
        println!("\t\tvar got string");
        println!("\t\tif err != nil {{");
        println!("\t\t\tgot = \"Err(\" + obsStr(err.Error()) + \")\"");
        println!("\t\t}} else {{");
        println!("\t\t\tgot = \"Ok(\" + {} + \")\"", inner.replace("__V__", "value"));
        println!("\t\t}}");
    } else if observe.is_empty() {
        println!("\t\tgot := {}({})", go_name, args.join(", "));
    } else {
        println!(
            "\t\tgot := {}({}({}))",
            observe,
            go_name,
            args.join(", ")
        );
    }
    let bad = match cmp {
        "optstr" => "!fidEq(got, c.want)".to_string(),
        "deep" => "!reflect.DeepEqual(got, c.want)".to_string(),
        _ => "got != c.want".to_string(),
    };
    println!("\t\tif {} {{", bad);
    println!(
        "\t\t\tt.Errorf(\"case %d: go = %v, rust = %v\", i, got, c.want)"
    );
    println!("\t\t}}");
    println!("\t}}");
    println!("}}");
    println!();
}
"###;

fn rust_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

pub(crate) fn harness(
    covered: &[Covered],
    cases: usize,
    program: &Program,
    vocabulary: &[String],
) -> String {
    let mut words: Vec<String> = vec![
        "a".to_string(),
        "z".to_string(),
        "/".to_string(),
        ":".to_string(),
        "-".to_string(),
        "_".to_string(),
        ".".to_string(),
        String::new(),
    ];
    for w in vocabulary {
        if !words.contains(w) {
            words.push(w.clone());
        }
    }
    let listed: Vec<String> = words.iter().map(|w| rust_string(w)).collect();
    let mut out = PRELUDE.replace(
        "const ALPHABET: &[&str] = &[];",
        &format!("const ALPHABET: &[&str] = &[{}];", listed.join(", ")),
    );
    let mut observers = String::new();
    let mut go_observers = String::new();
    let mut seen: Vec<String> = Vec::new();
    let needs_observe = covered.iter().any(|c| {
        matches!(
            c.ret,
            Observable::Enum(_) | Observable::Result(_) | Observable::Displayed(_)
        )
    });
    for c in covered {
        for (go_name, rust_path) in &c.enum_paths {
            if seen.contains(go_name) {
                continue;
            }
            seen.push(go_name.clone());
            if let Some(en) = program.enums.iter().find(|e| &e.go_name == go_name) {
                observers.push_str(&observe::rust_definition(en, rust_path));
                observers.push('\n');
                go_observers.push_str(&observe::go_definition(en));
                go_observers.push('\n');
            }
        }
    }
    if needs_observe {
        out.push_str(observe::RUST_PRELUDE);
        out.push_str(&observers);
    }
    let needs_reflect = covered.iter().any(|c| comparison(&c.ret) == "deep");
    out.push_str(&format!(
        "\nfn main() {{\n    header({needs_reflect}, {needs_observe});\n"
    ));
    if needs_observe {
        let go_src = format!("{}\n{}", observe::GO_PRELUDE, go_observers);
        for line in go_src.lines() {
            out.push_str(&format!("    println!(\"{{}}\", {});\n", rust_string(line)));
        }
        out.push_str("    println!();\n");
    }
    for c in covered {
        let fields: Vec<String> = c
            .params
            .iter()
            .map(|o| format!("\"{}\".to_string()", go_type(o)))
            .collect();
        out.push_str("    {\n");
        out.push_str("        let mut seed: u64 = 24029;\n");
        out.push_str("        let mut rows: Vec<(String, String)> = Vec::new();\n");
        out.push_str(&format!("        for _ in 0..{cases} {{\n"));
        for (i, o) in c.params.iter().enumerate() {
            let make = generator(o).unwrap_or("gen_string(&mut seed)");
            out.push_str(&format!("            let v{i} = {make};\n"));
        }
        let args: Vec<String> = c
            .params
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let rust_ty = c.sig.rust_params.get(i).cloned().unwrap_or_default();
                adapter(&rust_ty, &format!("v{i}")).unwrap_or_else(|| format!("v{i}"))
            })
            .collect();
        if let Observable::Result(payload) = &c.ret {
            out.push_str(&format!(
                "            let outcome = {}({});\n",
                c.rust_path,
                args.join(", ")
            ));
            let ok = match payload.as_ref() {
                Observable::Scalar(sc) => observe::rust_observer(*sc, "&value"),
                Observable::Enum(go_name) => {
                    let en = program.enums.iter().find(|e| &e.go_name == go_name);
                    match en {
                        Some(en) => format!("{}(&value)", observe::rust_fn_name(en)),
                        None => "obs_str(\"?\")".to_string(),
                    }
                }
                Observable::Displayed(_) => "obs_str(&value.to_string())".to_string(),
                Observable::Result(_) => "obs_str(\"?\")".to_string(),
            };
            out.push_str("            let got = match outcome {\n");
            out.push_str(&format!(
                "                Ok(value) => format!(\"Ok({{}})\", {ok}),\n"
            ));
            out.push_str(
                "                Err(e) => format!(\"Err({})\", obs_str(&e.to_string())),\n",
            );
            out.push_str("            };\n");
        } else {
            out.push_str(&format!(
                "            let got = {}({});\n",
                c.rust_path,
                args.join(", ")
            ));
        }
        let mut cells: Vec<String> = c
            .params
            .iter()
            .enumerate()
            .map(|(i, o)| literal(o, &format!("v{i}"), program))
            .collect();
        cells.push(literal(&c.ret, "got", program));
        let want_cell = cells.pop().unwrap_or_default();
        out.push_str("            let cells: Vec<String> = vec![\n");
        for cell in &cells {
            out.push_str(&format!("                {cell},\n"));
        }
        out.push_str("            ];\n");
        out.push_str(&format!(
            "            rows.push((cells.join(\", \"), {want_cell}));\n"
        ));
        out.push_str("        }\n");
        let observe_call = match &c.ret {
            Observable::Enum(go_name) => {
                let en = program.enums.iter().find(|e| &e.go_name == go_name);
                en.map(observe::go_fn_name).unwrap_or_default()
            }
            Observable::Displayed(_) => "!display".to_string(),
            Observable::Result(payload) => {
                let inner = match payload.as_ref() {
                    Observable::Scalar(sc) => observe::go_observer(*sc, "__V__"),
                    Observable::Enum(go_name) => {
                        let en = program.enums.iter().find(|e| &e.go_name == go_name);
                        match en {
                            Some(en) => format!("{}(__V__)", observe::go_fn_name(en)),
                            None => "\"?\"".to_string(),
                        }
                    }
                    Observable::Displayed(_) => "obsStr(__V__.String())".to_string(),
                    Observable::Result(_) => "\"?\"".to_string(),
                };
                format!("!result:{inner}")
            }
            _ => String::new(),
        };
        out.push_str(&format!(
            "        emit_test(\"{}\", &[{}], \"{}\", \"{}\", \"{}\", &rows);\n",
            c.sig.go_name,
            fields.join(", "),
            go_type(&c.ret),
            comparison(&c.ret),
            observe_call
        ));
        out.push_str("    }\n");
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_adapter_with_path_parameter_then_returns_path_from_string() {
        assert_eq!(adapter("&Path", "v0").as_deref(), Some("Path::new(&v0)"));
    }

    #[test]
    fn when_adapter_with_unreachable_type_then_returns_none() {
        assert!(adapter("&mutFile", "v0").is_none());
    }

    #[test]
    fn when_go_type_with_enum_then_returns_string() {
        assert_eq!(go_type(&Observable::Enum("Command".to_string())), "string");
    }

    #[test]
    fn when_harness_with_vocabulary_then_returns_source_holding_it() {
        let src = harness(&[], 1, &Program::default(), &["shell".to_string()]);
        assert!(src.contains("\"shell\""), "got: {src}");
    }
}
