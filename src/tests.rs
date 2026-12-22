use std::collections::HashMap;

use syn::spanned::Spanned;

use crate::TranspileError;
use crate::contract::*;
use crate::functions::*;

#[derive(Debug, Clone, PartialEq)]
pub struct Substitution {
    pub module: String,
    pub rust_name: &'static str,
    pub go_name: &'static str,
    pub reason: &'static str,
}

pub(crate) const TEST_SUBSTITUTIONS: &[(&str, &str, &str)] = &[(
    "generate_random_string",
    "testRandomString",
    "Rust reads /dev/urandom (a filesystem dependency); the Go form uses \
     math/rand/v2 in-process so the translated test stays small",
)];

pub(crate) fn substitution_for(
    rust_name: &str,
) -> Option<(&'static str, &'static str, &'static str)> {
    TEST_SUBSTITUTIONS
        .iter()
        .find(|(name, _, _)| *name == rust_name)
        .copied()
}

pub(crate) fn is_cfg_test(m: &syn::ItemMod) -> bool {
    m.attrs.iter().any(|a| {
        a.path().is_ident("cfg")
            && a.meta
                .require_list()
                .is_ok_and(|l| l.tokens.to_string() == "test")
    })
}

pub(crate) fn has_test_attr(f: &syn::ItemFn) -> bool {
    f.attrs.iter().any(|a| a.path().is_ident("test"))
}

pub(crate) fn test_helper_go_name(module: &str, rust_name: &str) -> String {
    let mut prefix = to_go_name(module);
    if let Some(first) = prefix.get_mut(0..1) {
        first.make_ascii_lowercase();
    }
    format!("{prefix}{}", to_go_name(rust_name))
}

pub(crate) fn emit_tests(
    file: &syn::File,
    ctx: &Program,
    module: &str,
    substitutions: &mut Vec<Substitution>,
) -> Result<Option<String>> {
    let test_mod = file.items.iter().find_map(|i| match i {
        syn::Item::Mod(m) if is_cfg_test(m) => Some(m),
        _ => None,
    });
    let Some(test_mod) = test_mod else {
        return Ok(None);
    };
    let Some((_, items)) = &test_mod.content else {
        return Ok(None);
    };
    let mut extra_fns: HashMap<String, FnSig> = HashMap::new();
    let mut untranslatable: Vec<(String, String)> = Vec::new();
    for item in items {
        if let syn::Item::Fn(f) = item
            && !has_test_attr(f)
        {
            let rust_name = f.sig.ident.to_string();
            match fn_sig(&f.sig, None, &ctx.reg) {
                Ok(mut sig) => {
                    sig.go_name = test_helper_go_name(module, &rust_name);
                    extra_fns.insert(rust_name, sig);
                }
                Err(e) => {
                    let why = match &e {
                        TranspileError::Unsupported { construct, .. } => construct.clone(),
                        other => other.to_string(),
                    };
                    untranslatable.push((rust_name, why));
                }
            }
        }
    }
    let mut body = String::new();
    let mut local_subs: Vec<Substitution> = Vec::new();
    for item in items {
        match item {
            syn::Item::Use(_) => {}
            syn::Item::Fn(f) => {
                if has_test_attr(f) {
                    let go_name = format!("Test{}", to_go_name(&f.sig.ident.to_string()));
                    let mut em = Emitter {
                        ctx,
                        extra_fns: &extra_fns,
                        self_enum: None,
                        ret: None,
                        returns_error: false,
                        scopes: vec![HashMap::new()],
                        out: String::new(),
                        prelude: Vec::new(),
                        tmp_counter: 0,
                        substitutions: Vec::new(),
                        aliases: HashMap::new(),
                        vec_elems: HashMap::new(),
                        probe_depth: 0,
                        assign_types: HashMap::new(),
                        result_errs: HashMap::new(),
                        untranslatable: &untranslatable,
                    };
                    em.block(&f.block, 1, &Sink::Discard)?;
                    local_subs.append(&mut em.substitutions);
                    body.push_str(&format!(
                        "func {go_name}(t *testing.T) {{\n{}}}\n\n",
                        em.out
                    ));
                } else if extra_fns.contains_key(&f.sig.ident.to_string()) {
                    let override_name = extra_fns
                        .get(&f.sig.ident.to_string())
                        .map(|s| s.go_name.clone());
                    body.push_str(&emit_fn_code_tracked(
                        ctx,
                        &extra_fns,
                        &f.sig,
                        &f.block,
                        None,
                        override_name.as_deref(),
                        &mut local_subs,
                        &untranslatable,
                    )?);
                }
            }
            other => return unsupported("test module item", other.span()),
        }
    }
    for (rust_name, why) in &untranslatable {
        let go_name = test_helper_go_name(module, rust_name);
        if body.contains(&format!("{go_name}(")) {
            return Err(TranspileError::Unsupported {
                construct: format!(
                    "test helper {rust_name} ({why}) is referenced by a translated test",
                ),
                line: 0,
            });
        }
    }
    for s in &mut local_subs {
        s.module = module.to_string();
    }
    substitutions.append(&mut local_subs);
    Ok(Some(body))
}

pub(crate) fn push_test_helpers_for(uses: &str, body: &mut String) {
    if uses.contains("eqStrPtr(") {
        body.push_str(
            "func eqStrPtr(a, b *string) bool {\n\tif a == nil || b == nil {\n\t\treturn a == b\n\t}\n\treturn *a == *b\n}\n\n",
        );
    }
    if uses.contains("fmtStrPtr(") {
        body.push_str(
            "func fmtStrPtr(v *string) string {\n\tif v == nil {\n\t\treturn \"<nil>\"\n\t}\n\treturn *v\n}\n\n",
        );
    }
    if uses.contains("testRandomString(") {
        body.push_str(
            "func testRandomString(n int) string {\n\tb := make([]byte, n)\n\tfor i := range b {\n\t\tb[i] = byte('a' + rand.IntN(26))\n\t}\n\treturn string(b)\n}\n\n",
        );
    }
}

pub(crate) fn test_header() -> String {
    String::from("//go:build small\n\npackage devcontainer\n\n")
}

#[cfg(test)]
mod unit {
    use crate::{Module, TranspileError, transpile, transpile_crate};

    const FS_HELPER: &str = r#"
pub fn f(a: &str) -> String { a.to_string() }

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    fn fixture() -> File { File::open("/etc/hostname").unwrap() }

    fn name() -> String { let _h = fixture(); "x".to_string() }

    #[test]
    fn when_f_then_echoes() { assert_eq!(f(&name()), "x"); }
}
"#;

    const URANDOM_HELPER: &str = r#"
pub fn f(a: &str) -> String { a.to_string() }

#[cfg(test)]
mod tests {
    use super::*;
    use random_string::{CharacterType, generate_random_string};
    use std::fs::File;

    fn urandom() -> File { File::open("/dev/urandom").unwrap() }

    fn random_name() -> String {
        generate_random_string(8, &[CharacterType::Lowercase], "", &mut urandom())
    }

    #[test]
    fn t() { let n = random_name(); assert_eq!(f(&n), n); }
}
"#;

    #[test]
    fn when_transpile_with_undeclared_dependency_then_returns_unsupported() {
        let err = transpile(FS_HELPER).unwrap_err();
        match err {
            TranspileError::Unsupported { construct, .. } => {
                assert!(construct.contains("fixture"), "got: {construct}");
                assert!(construct.contains("File"), "got: {construct}");
            }
            other => panic!("expected Unsupported, got {other:?}"),
        }
    }

    #[test]
    fn when_transpile_crate_with_tests_then_returns_small_build_tag() {
        let out = transpile_crate(&[Module { name: "m".to_string(), rust_path: String::new(), source: "pub fn f(a: &str) -> String { a.to_string() }\n#[cfg(test)]\nmod tests { use super::*; #[test] fn t() { assert_eq!(f(\"a\"), \"a\"); } }".to_string() }]).unwrap();
        assert!(
            out.files
                .iter()
                .find(|(n, _)| n == "m_test.go")
                .map(|(_, c)| c.clone())
                .unwrap()
                .starts_with("//go:build small")
        );
        assert!(out.substitutions.is_empty());
    }

    #[test]
    fn when_transpile_crate_with_substitution_then_returns_its_record() {
        let out = transpile_crate(&[Module {
            name: "m".to_string(),
            rust_path: String::new(),
            source: URANDOM_HELPER.to_string(),
        }])
        .unwrap();
        assert_eq!(out.substitutions.len(), 1);
        let sub = &out.substitutions[0];
        assert_eq!(sub.rust_name, "generate_random_string");
        assert_eq!(sub.go_name, "testRandomString");
        assert_eq!(sub.module, "m");
    }

    #[test]
    fn when_transpile_crate_with_substitution_then_returns_no_trace_of_it() {
        let out = transpile_crate(&[Module {
            name: "m".to_string(),
            rust_path: String::new(),
            source: URANDOM_HELPER.to_string(),
        }])
        .unwrap();
        let tests = out
            .files
            .iter()
            .find(|(n, _)| n == "m_test.go")
            .map(|(_, c)| c.clone())
            .unwrap();
        assert!(!tests.contains("mUrandom"));
        assert!(!tests.contains("File"));
    }
}
