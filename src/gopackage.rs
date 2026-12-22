use std::collections::HashMap;

use syn::spanned::Spanned;

use crate::TranspileError;
use crate::contract::*;
use crate::functions::*;
use crate::gotype::{map_type, tuple_go_name};
use crate::products::*;
use crate::sums::*;
use crate::tests::*;

pub struct Module {
    pub name: String,
    pub rust_path: String,
    pub source: String,
}

#[derive(Debug)]
pub struct GoOutput {
    pub code: String,
    pub tests: Option<String>,
}

#[derive(Debug, Default)]
pub struct CrateOutput {
    pub files: Vec<(String, String)>,
    pub substitutions: Vec<Substitution>,
}

pub(crate) fn emit_imports(body: &str) -> String {
    let candidates = [
        ("fmt.", "fmt"),
        ("maps.", "maps"),
        ("math.", "math"),
        ("rand.", "math/rand/v2"),
        ("filepath.", "path/filepath"),
        ("reflect.", "reflect"),
        ("slices.", "slices"),
        ("strconv.", "strconv"),
        ("strings.", "strings"),
        ("utf8.", "unicode/utf8"),
        ("testing.", "testing"),
    ];
    let needed: Vec<&str> = candidates
        .iter()
        .filter(|(needle, _)| body.contains(needle))
        .map(|(_, path)| *path)
        .collect();
    if needed.is_empty() {
        return String::new();
    }
    let mut out = String::from("import (\n");
    for path in needed {
        out.push_str(&format!("\t\"{path}\"\n"));
    }
    out.push_str(")\n\n");
    out
}

pub(crate) fn push_helpers_for(uses: &str, body: &mut String) {
    let need_map_get = uses.contains("mapGet(");
    let need_str_or = uses.contains("strOr(");
    let need_str_or_empty = uses.contains("strOrEmpty(");
    if need_map_get {
        body.push_str(
            "func mapGet(m map[string]string, key string) *string {\n\tif v, ok := m[key]; ok {\n\t\treturn &v\n\t}\n\treturn nil\n}\n\n",
        );
    }
    if need_str_or {
        body.push_str(
            "func strOr(v *string, def string) string {\n\tif v != nil {\n\t\treturn *v\n\t}\n\treturn def\n}\n\n",
        );
    }
    if need_str_or_empty {
        body.push_str(
            "func strOrEmpty(v *string) string {\n\tif v != nil {\n\t\treturn *v\n\t}\n\treturn \"\"\n}\n\n",
        );
    }
    if uses.contains("strCut(") {
        body.push_str(
            "func strCut(s, sep string) *TupleStringString {\n\ta, b, ok := strings.Cut(s, sep)\n\tif !ok {\n\t\treturn nil\n\t}\n\treturn &TupleStringString{F0: a, F1: b}\n}\n\n",
        );
    }
    if uses.contains("strRCut(") {
        body.push_str(
            "func strRCut(s, sep string) *TupleStringString {\n\ti := strings.LastIndex(s, sep)\n\tif i < 0 {\n\t\treturn nil\n\t}\n\treturn &TupleStringString{F0: s[:i], F1: s[i+len(sep):]}\n}\n\n",
        );
    }
    if uses.contains("strFind(") {
        body.push_str(
            "func strFind(s, sep string) *int {\n\ti := strings.Index(s, sep)\n\tif i < 0 {\n\t\treturn nil\n\t}\n\treturn &i\n}\n\n",
        );
    }
    if uses.contains("strPtr(") {
        body.push_str("func strPtr(v string) *string {\n\treturn &v\n}\n\n");
    }
    if uses.contains("sliceNth(") {
        body.push_str(
            "func sliceNth(s []string, n int) *string {\n\tif n < 0 || n >= len(s) {\n\t\treturn nil\n\t}\n\treturn &s[n]\n}\n\n",
        );
    }
    if uses.contains("pathBase(") {
        body.push_str(
            "func pathBase(p string) *string {\n\tb := filepath.Base(p)\n\tif b == \"/\" || b == \".\" {\n\t\treturn nil\n\t}\n\treturn &b\n}\n\n",
        );
    }
    if uses.contains("orDefault(") {
        body.push_str(
            "func orDefault[T any](v *T, def T) T {\n\tif v == nil {\n\t\treturn def\n\t}\n\treturn *v\n}\n\n",
        );
    }
    if uses.contains("utf8Decode(") {
        body.push_str(
            "func utf8Decode(b []byte) *string {\n\tif !utf8.Valid(b) {\n\t\treturn nil\n\t}\n\ts := string(b)\n\treturn &s\n}\n\n",
        );
    }
    if uses.contains("runeFrom(") {
        body.push_str(
            "func runeFrom(v int) *rune {\n\tif v < 0 || v > 0x10FFFF || (v >= 0xD800 && v <= 0xDFFF) {\n\t\treturn nil\n\t}\n\tr := rune(v)\n\treturn &r\n}\n\n",
        );
    }
    if uses.contains("narrowint(") {
        body.push_str(
            "func narrowint(v uint64) *int {\n\tif v > uint64(^uint(0)>>1) {\n\t\treturn nil\n\t}\n\tn := int(v)\n\treturn &n\n}\n\n",
        );
    }
    if uses.contains("narrowuint64(") {
        body.push_str("func narrowuint64(v uint64) *uint64 {\n\tn := v\n\treturn &n\n}\n\n");
    }
    if uses.contains("parseIntBase(") {
        body.push_str(
            "func parseIntBase(s string, base int) *int {\n\tv, err := strconv.ParseInt(s, base, 64)\n\tif err != nil {\n\t\treturn nil\n\t}\n\tn := int(v)\n\treturn &n\n}\n\n",
        );
    }
    if uses.contains("parseFloat(") {
        body.push_str(
            "func parseFloat(s string) *float64 {\n\tv, err := strconv.ParseFloat(s, 64)\n\tif err != nil {\n\t\treturn nil\n\t}\n\treturn &v\n}\n\n",
        );
    }
    if uses.contains("parseInt(") {
        body.push_str(
            "func parseInt(s string) *int {\n\tv, err := strconv.Atoi(s)\n\tif err != nil {\n\t\treturn nil\n\t}\n\treturn &v\n}\n\n",
        );
    }
    if uses.contains("sliceRange(") {
        body.push_str(
            "func sliceRange[T any](s []T, lo, hi int) *[]T {\n\tif lo < 0 || hi > len(s) || lo > hi {\n\t\treturn nil\n\t}\n\tout := s[lo:hi]\n\treturn &out\n}\n\n",
        );
    }
    if uses.contains("sliceGet(") {
        body.push_str(
            "func sliceGet[T any](s []T, i int) *T {\n\tif i < 0 || i >= len(s) {\n\t\treturn nil\n\t}\n\treturn &s[i]\n}\n\n",
        );
    }
}

pub(crate) fn assemble(header: &str, body: &str) -> String {
    format!(
        "{header}{}{}\n",
        emit_imports(body),
        body.trim_end_matches('\n')
    )
}

struct LiteralCollector(Vec<String>);

impl LiteralCollector {
    fn scan_tokens(&mut self, tokens: proc_macro2::TokenStream) {
        for tt in tokens {
            match tt {
                proc_macro2::TokenTree::Literal(l) => {
                    if let Ok(s) = syn::parse_str::<syn::LitStr>(&l.to_string()) {
                        self.0.push(s.value());
                    }
                }
                proc_macro2::TokenTree::Group(g) => self.scan_tokens(g.stream()),
                _ => {}
            }
        }
    }
}

impl<'ast> syn::visit::Visit<'ast> for LiteralCollector {
    fn visit_lit_str(&mut self, l: &'ast syn::LitStr) {
        self.0.push(l.value());
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        self.scan_tokens(m.tokens.clone());
    }
}

pub(crate) fn fidelity_plan(modules: &[Module], cases: usize) -> Result<crate::FidelityPlan> {
    let parsed: Vec<syn::File> = modules
        .iter()
        .map(|m| syn::parse_file(&m.source).map_err(TranspileError::Parse))
        .collect::<Result<_>>()?;
    let ctx = collect(&parsed)?;
    let mut rust_paths = Vec::new();
    for (module, file) in modules.iter().zip(&parsed) {
        if module.rust_path.is_empty() {
            continue;
        }
        for item in &file.items {
            match item {
                syn::Item::Fn(f) if matches!(f.vis, syn::Visibility::Public(_)) => {
                    let name = f.sig.ident.to_string();
                    rust_paths.push((name.clone(), format!("{}::{}", module.rust_path, name)));
                }
                #[allow(unreachable_patterns)]
                syn::Item::Fn(_) => {}
                syn::Item::Impl(imp) => {
                    let target = impl_target(imp)?;
                    for ii in &imp.items {
                        if let syn::ImplItem::Fn(m) = ii {
                            if m.sig.receiver().is_some()
                                || !matches!(m.vis, syn::Visibility::Public(_))
                            {
                                continue;
                            }
                            let name = m.sig.ident.to_string();
                            rust_paths.push((
                                format!("{target}::{name}"),
                                format!("{}::{}::{}", module.rust_path, target, name),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut type_paths = Vec::new();
    for (module, file) in modules.iter().zip(&parsed) {
        if module.rust_path.is_empty() {
            continue;
        }
        for item in &file.items {
            if let syn::Item::Enum(e) = item {
                if matches!(e.vis, syn::Visibility::Public(_)) {
                    let name = e.ident.to_string();
                    type_paths.push((name.clone(), format!("{}::{}", module.rust_path, name)));
                }
            }
        }
    }
    let mut vocabulary: Vec<String> = Vec::new();
    for file in &parsed {
        let mut v = LiteralCollector(Vec::new());
        syn::visit::Visit::visit_file(&mut v, file);
        for lit in v.0 {
            if !lit.is_empty() && lit.len() <= 200 && !vocabulary.contains(&lit) {
                vocabulary.push(lit);
            }
        }
    }
    vocabulary.sort();
    let (covered, skipped) = crate::fidelity::classify(&ctx, &rust_paths, &type_paths);
    Ok(crate::FidelityPlan {
        harness: crate::fidelity::harness(&covered, cases, &ctx, &vocabulary),
        covered: covered.iter().map(|c| c.rust_path.clone()).collect(),
        skipped: skipped
            .into_iter()
            .map(|s| (s.rust_name, s.reason))
            .collect(),
    })
}

pub(crate) fn emit_crate(modules: &[Module]) -> Result<CrateOutput> {
    let parsed: Vec<syn::File> = modules
        .iter()
        .map(|m| syn::parse_file(&m.source).map_err(TranspileError::Parse))
        .collect::<Result<_>>()?;
    let names: Vec<String> = modules.iter().map(|m| m.name.clone()).collect();
    let ctx = collect_named(&parsed, &names)?;
    let mut out = CrateOutput::default();
    let mut all_code = String::new();
    let mut all_tests = String::new();
    for (module, file) in modules.iter().zip(&parsed) {
        let body = emit_module_body(file, &ctx).map_err(|e| e.in_module(&module.name))?;
        all_code.push_str(&body);
        out.files.push((
            format!("{}.go", module.name),
            assemble("package devcontainer\n\n", &body),
        ));
        if let Some(tests) = emit_tests(file, &ctx, &module.name, &mut out.substitutions)
            .map_err(|e| e.in_module(&module.name))?
        {
            all_tests.push_str(&tests);
            out.files.push((
                format!("{}_test.go", module.name),
                assemble(&test_header(), &tests),
            ));
        }
    }
    let mut helpers = String::new();
    for elems in ctx.reg.tuples.borrow().iter() {
        let fields: Vec<FieldDef> = elems
            .iter()
            .enumerate()
            .map(|(i, t)| FieldDef {
                rust_name: Some(i.to_string()),
                go_name: format!("F{i}"),
                ty: t.clone(),
            })
            .collect();
        helpers.push_str(&format!("type {} struct {{\n", tuple_go_name(elems)));
        helpers.push_str(&render_fields(&fields));
        helpers.push_str("}\n\n");
    }
    push_helpers_for(&format!("{all_code}{all_tests}"), &mut helpers);
    if !helpers.is_empty() {
        out.files.push((
            "runtime.go".to_string(),
            assemble("package devcontainer\n\n", &helpers),
        ));
    }
    if let Some(probes) = crate::valuesemantics::emit(&ctx) {
        out.files.push((
            "valuesemantics_test.go".to_string(),
            assemble(&test_header(), &probes),
        ));
    }
    let mut test_helpers = String::new();
    push_test_helpers_for(&all_tests, &mut test_helpers);
    if !test_helpers.is_empty() {
        out.files.push((
            "runtime_test.go".to_string(),
            assemble(&test_header(), &test_helpers),
        ));
    }
    Ok(out)
}

pub(crate) fn emit(file: &syn::File) -> Result<GoOutput> {
    let ctx = collect(std::slice::from_ref(file))?;
    let mut body = emit_module_body(file, &ctx)?;
    push_helpers_for(&body.clone(), &mut body);
    let code = assemble("package devcontainer\n\n", &body);
    let mut subs = Vec::new();
    let tests = match emit_tests(file, &ctx, "tests", &mut subs)? {
        Some(mut t) => {
            push_test_helpers_for(&t.clone(), &mut t);
            Some(assemble(&test_header(), &t))
        }
        None => None,
    };
    Ok(GoOutput { code, tests })
}

fn emit_display(ctx: &Program, imp: &syn::ItemImpl, target: &str) -> Result<String> {
    let method = match ctx.display_method(target) {
        Some(m) => m,
        None => return unsupported("Display impl on unknown type", imp.span()),
    };
    let fmt = imp.items.iter().find_map(|ii| match ii {
        syn::ImplItem::Fn(m) if m.sig.ident == "fmt" => Some(m),
        _ => None,
    });
    let fmt = match fmt {
        Some(m) => m,
        None => return unsupported("Display impl without fmt", imp.span()),
    };
    let en = ctx.enums.iter().find(|e| e.rust_name == target);
    let go_target = match en {
        Some(e) => e.go_name.clone(),
        None => match ctx.structs.iter().find(|d| d.rust_name == target) {
            Some(d) => d.go_name.clone(),
            None => return unsupported("Display impl on unknown type", imp.span()),
        },
    };
    let helper = {
        let mut c = go_target.chars();
        let lower = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or('x');
        format!("{lower}{}{method}", c.as_str())
    };
    let no_extra: HashMap<String, FnSig> = HashMap::new();
    let mut sig = fmt.sig.clone();
    sig.ident = syn::Ident::new(&helper, fmt.sig.ident.span());
    sig.inputs = syn::punctuated::Punctuated::new();
    sig.output = syn::parse_quote!(-> String);
    let is_interface = en.is_some_and(|e| e.has_data);
    let mut out = String::new();
    let receiver_enum = en.filter(|e| e.has_data);
    let code = emit_fn_code(
        ctx,
        &no_extra,
        &sig,
        &fmt.block,
        receiver_enum,
        Some(&helper),
    )?;
    if is_interface {
        out.push_str(&code.replacen(
            &format!("func {helper}()"),
            &format!("func {helper}(v {go_target})"),
            1,
        ));
        if let Some(e) = en {
            for variant in &e.variants {
                out.push_str(&format!(
                    "func (v {}{}) {method}() string {{\n\treturn {helper}(v)\n}}\n\n",
                    e.go_name, variant.name
                ));
            }
        }
    } else {
        out.push_str(&code.replacen(
            &format!("func {helper}()"),
            &format!("func (v {go_target}) {method}()"),
            1,
        ));
    }
    Ok(out)
}

pub(crate) fn emit_module_body(file: &syn::File, ctx: &Program) -> Result<String> {
    let no_extra: HashMap<String, FnSig> = HashMap::new();
    let mut body = String::new();
    for item in &file.items {
        match item {
            syn::Item::Use(_) => {}
            syn::Item::Enum(e) => {
                let name = e.ident.to_string();
                if let Some(en) = ctx.enums.iter().find(|en| en.rust_name == name) {
                    emit_enum(&mut body, en, ctx.display_method(&en.rust_name));
                }
            }
            syn::Item::Struct(s) => {
                let name = s.ident.to_string();
                if let Some(sd) = ctx.structs.iter().find(|d| d.rust_name == name) {
                    emit_struct(&mut body, sd);
                }
            }
            syn::Item::Impl(imp) => {
                let target = impl_target(imp)?;
                match impl_kind(imp)? {
                    ImplKind::ErrorMarker => continue,
                    ImplKind::Display => {
                        body.push_str(&emit_display(ctx, imp, &target)?);
                        continue;
                    }
                    ImplKind::Inherent => {}
                }
                let en = ctx.enums.iter().find(|en| en.rust_name == target);
                let is_struct = ctx.structs.iter().any(|d| d.rust_name == target);
                if en.is_none() && !is_struct {
                    return unsupported("impl on unknown type", imp.span());
                }
                for ii in &imp.items {
                    if let syn::ImplItem::Const(c) = ii {
                        let name = c.ident.to_string();
                        let key = format!("{target}::{name}");
                        if let Some((_, go_name, ty)) =
                            ctx.consts.iter().find(|(k, _, _)| k == &key)
                        {
                            let mut em = Emitter::detached(&ctx);
                            let (value, _) = em.expr(&c.expr, Some(ty))?;
                            body.push_str(&format!(
                                "var {go_name} {} = {}\n\n",
                                ty.render(),
                                value
                            ));
                        }
                        continue;
                    }
                    if let syn::ImplItem::Fn(m) = ii {
                        let name = m.sig.ident.to_string();
                        let override_name = if m.sig.receiver().is_some() {
                            None
                        } else {
                            ctx.fns
                                .get(&format!("{target}::{name}"))
                                .map(|s| s.go_name.clone())
                        };
                        body.push_str(&emit_fn_code(
                            &ctx,
                            &no_extra,
                            &m.sig,
                            &m.block,
                            en,
                            override_name.as_deref(),
                        )?);
                    }
                }
            }
            syn::Item::Fn(f) => {
                body.push_str(&emit_fn_code(
                    &ctx, &no_extra, &f.sig, &f.block, None, None,
                )?);
            }
            syn::Item::Const(c) => {
                let ty = map_type(&c.ty, None, &ctx.reg)?;
                let mut em = Emitter::detached(ctx);
                let (value, _) = em.expr(&c.expr, Some(&ty))?;
                body.push_str(&format!(
                    "const {} {} = {}\n\n",
                    to_go_name(&c.ident.to_string()),
                    ty.render(),
                    value
                ));
            }
            syn::Item::Mod(m) if is_cfg_test(m) => {}
            other => return unsupported("item", other.span()),
        }
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use crate::{Module, transpile_crate};

    #[test]
    fn types_resolve_across_modules_of_one_package() {
        let out = transpile_crate(&[
            Module {
                name: "config".to_string(),
                rust_path: String::new(),
                source: "pub struct Cfg { pub name: String }".to_string(),
            },
            Module {
                name: "args".to_string(),
                rust_path: String::new(),
                source:
                    "use super::config::Cfg;\npub fn take(c: &Cfg) -> String { c.name.clone() }"
                        .to_string(),
            },
        ])
        .unwrap();
        let args = out
            .files
            .iter()
            .find(|(n, _)| n == "args.go")
            .map(|(_, c)| c.clone())
            .unwrap();
        assert!(args.contains("func Take(c Cfg) string {"));
        assert!(args.contains("return c.Name"));
    }

    #[test]
    fn a_shared_helper_is_defined_once_per_package() {
        let source = "use std::collections::HashMap;\npub fn f(m: &HashMap<String, String>, k: &str) -> String { m.get(k).cloned().unwrap_or_default() }";
        let out = transpile_crate(&[
            Module {
                name: "a".to_string(),
                rust_path: String::new(),
                source: source.to_string(),
            },
            Module {
                name: "b".to_string(),
                rust_path: String::new(),
                source: source.replace("fn f(", "fn g("),
            },
        ])
        .unwrap();
        assert!(out.files.iter().any(|(n, _)| n == "runtime.go"));
        let defs: usize = out
            .files
            .iter()
            .map(|(_, c)| c.matches("func mapGet(").count())
            .sum();
        assert_eq!(defs, 1);
    }

    #[test]
    fn each_module_becomes_its_own_go_file() {
        let out = transpile_crate(&[Module {
            name: "shell".to_string(),
            rust_path: String::new(),
            source: "pub fn f(a: &str) -> String { a.to_string() }".to_string(),
        }])
        .unwrap();
        assert!(out.files.iter().any(|(n, _)| n == "shell.go"));
    }
}
