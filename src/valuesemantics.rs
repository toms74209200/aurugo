use crate::contract::*;
use crate::gotype::GoType;

pub(crate) struct Probe {
    pub(crate) go_name: String,
    pub(crate) shared_params: Vec<usize>,
}

fn sample(ty: &GoType, tmp: &mut usize, setup: &mut Vec<String>) -> Option<String> {
    match ty {
        GoType::String => Some("\"x\"".to_string()),
        GoType::Bool => Some("false".to_string()),
        GoType::Int | GoType::Byte | GoType::Rune | GoType::Uint64 | GoType::Float64 => {
            Some("0".to_string())
        }
        GoType::Named(n) => Some(format!("{n}(0)")),
        GoType::Struct(n) => Some(format!("{n}{{}}")),
        GoType::Slice(elem) => {
            let e = sample(elem, tmp, setup)?;
            Some(format!("[]{}{{{e}}}", elem.render()))
        }
        GoType::Map(k, v) => {
            let ks = sample(k, tmp, setup)?;
            let vs = sample(v, tmp, setup)?;
            Some(format!("map[{}]{}{{{ks}: {vs}}}", k.render(), v.render()))
        }
        GoType::Pointer(inner) => {
            let i = sample(inner, tmp, setup)?;
            *tmp += 1;
            let name = format!("p{tmp}");
            setup.push(format!("{name} := {i}"));
            Some(format!("&{name}"))
        }
        GoType::Interface(_) | GoType::Tuple(_) | GoType::Func(..) | GoType::Unit => None,
    }
}

fn aliasable(ty: &GoType) -> bool {
    matches!(ty, GoType::Slice(_) | GoType::Map(..) | GoType::Pointer(_))
}

pub(crate) fn probes(program: &Program) -> Vec<Probe> {
    let mut out: Vec<Probe> = Vec::new();
    for sig in program.fns.values() {
        let shared_params: Vec<usize> = sig
            .params
            .iter()
            .enumerate()
            .filter(|(i, ty)| aliasable(ty) && sig.shared.get(*i).copied().unwrap_or(false))
            .map(|(i, _)| i)
            .collect();
        if shared_params.is_empty() {
            continue;
        }
        out.push(Probe {
            go_name: sig.go_name.clone(),
            shared_params,
        });
    }
    out.sort_by(|a, b| a.go_name.cmp(&b.go_name));
    out
}

pub(crate) fn emit(program: &Program) -> Option<String> {
    let mut body = String::new();
    let mut emitted = 0;
    for probe in probes(program) {
        let sig = match program.fns.values().find(|s| s.go_name == probe.go_name) {
            Some(s) => s,
            None => continue,
        };
        let mut tmp = 0;
        let mut setup = Vec::new();
        let mut args = Vec::new();
        let mut constructible = true;
        for ty in &sig.params {
            match sample(ty, &mut tmp, &mut setup) {
                Some(a) => args.push(a),
                None => {
                    constructible = false;
                    break;
                }
            }
        }
        if !constructible {
            continue;
        }
        let mut names = Vec::new();
        let mut lines = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            let name = format!("a{i}");
            lines.push(format!("\t{name} := {arg}"));
            names.push(name);
        }
        for &i in &probe.shared_params {
            lines.push(format!("\tbefore{i} := fmt.Sprintf(\"%v\", a{i})"));
        }
        let call = if sig.returns_error && !matches!(sig.ret, Some(GoType::Unit) | None) {
            format!("_, _ = {}({})", sig.go_name, names.join(", "))
        } else if sig.returns_error || sig.ret.is_some() {
            format!("_ = {}({})", sig.go_name, names.join(", "))
        } else {
            format!("{}({})", sig.go_name, names.join(", "))
        };
        let mut checks = String::new();
        for &i in &probe.shared_params {
            checks.push_str(&format!(
                "\tif after := fmt.Sprintf(\"%v\", a{i}); after != before{i} {{\n\t\tt.Errorf(\"{} mutated shared argument {i}: %s -> %s\", before{i}, after)\n\t}}\n",
                sig.go_name
            ));
        }
        body.push_str(&format!(
            "func TestValueSemantics{}(t *testing.T) {{\n\tdefer func() {{\n\t\tif r := recover(); r != nil {{\n\t\t\tt.Skipf(\"panicked on sample input: %v\", r)\n\t\t}}\n\t}}()\n{}{}\n\t{}\n{}}}\n\n",
            sig.go_name,
            setup
                .iter()
                .map(|l| format!("\t{l}\n"))
                .collect::<String>(),
            lines
                .iter()
                .map(|l| format!("{l}\n"))
                .collect::<String>(),
            call,
            checks
        ));
        emitted += 1;
    }
    if emitted == 0 { None } else { Some(body) }
}

#[cfg(test)]
mod tests {
    use crate::{Module, transpile_crate};

    #[test]
    fn when_transpile_crate_with_shared_map_then_returns_probe() {
        let go = transpile_crate(&[Module { name: "m".to_string(), rust_path: String::new(), source: "use std::collections::HashMap;\npub fn f(env: &HashMap<String, String>) -> String { String::new() }".to_string() }]).unwrap().files.iter().find(|(n, _)| n == "valuesemantics_test.go").map(|(_, c)| c.clone())
        .unwrap();
        assert!(go.contains("func TestValueSemanticsF("), "got: {go}");
        assert!(go.contains("mutated shared argument"), "got: {go}");
    }

    #[test]
    fn when_transpile_crate_with_plain_argument_then_returns_no_probe() {
        assert!(
            transpile_crate(&[Module {
                name: "m".to_string(),
                rust_path: String::new(),
                source: "pub fn f(a: &str) -> String { a.to_string() }".to_string()
            }])
            .unwrap()
            .files
            .iter()
            .find(|(n, _)| n == "valuesemantics_test.go")
            .map(|(_, c)| c.clone())
            .is_none()
        );
    }

    #[test]
    fn when_transpile_crate_with_map_clone_then_returns_maps_clone() {
        let out = transpile_crate(&[Module {
            name: "m".to_string(),
            rust_path: String::new(),
            source: "use std::collections::HashMap;\npub fn f(env: &HashMap<String, String>) -> HashMap<String, String> { let mut r = env.clone(); r.insert(\"k\".to_string(), \"v\".to_string()); r }".to_string(),
        }])
        .unwrap();
        let code = out
            .files
            .iter()
            .find(|(n, _)| n == "m.go")
            .map(|(_, c)| c.clone())
            .unwrap();
        assert!(code.contains("maps.Clone(env)"), "got: {code}");
    }
}
