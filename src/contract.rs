use std::collections::{HashMap, HashSet};

use proc_macro2::{Span, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::visit::Visit;

use crate::TranspileError;
use crate::gotype::{GoType, TypeRegistry, is_result, map_type};
use crate::tests::Substitution;

pub(crate) type Result<T> = std::result::Result<T, TranspileError>;

pub(crate) fn unsupported<T>(construct: &str, span: Span) -> Result<T> {
    Err(TranspileError::Unsupported {
        construct: construct.to_string(),
        line: span.start().line,
    })
}

pub(crate) fn to_go_name(rust_name: &str) -> String {
    let mut result = String::new();
    let mut capitalize_next = true;
    for c in rust_name.chars() {
        if c == '_' {
            capitalize_next = true;
        } else if capitalize_next {
            result.push(c.to_ascii_uppercase());
            capitalize_next = false;
        } else {
            result.push(c);
        }
    }
    result
}

pub(crate) fn go_keyword_escape(name: &str) -> String {
    match name {
        "default" => "defaultVal".to_string(),
        "byte" => "b".to_string(),
        "type" => "typ".to_string(),
        "func" => "fn_".to_string(),
        "var" => "v".to_string(),
        "range" => "rng".to_string(),
        "map" => "m".to_string(),
        "select" => "sel".to_string(),
        _ => name.to_string(),
    }
}

pub(crate) fn escape_go_str(s: &str) -> String {
    let mut out = String::new();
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
    out
}

pub(crate) fn is_simple_ident(code: &str) -> bool {
    !code.is_empty()
        && code
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        && code.chars().all(|c| c.is_alphanumeric() || c == '_')
}

#[derive(Clone)]
pub(crate) struct FieldDef {
    pub(crate) rust_name: Option<String>,
    pub(crate) go_name: String,
    pub(crate) ty: GoType,
}

pub(crate) fn field_defs(
    fields: &syn::Fields,
    self_target: &str,
    reg: &TypeRegistry,
) -> Result<Vec<FieldDef>> {
    match fields {
        syn::Fields::Unit => Ok(Vec::new()),
        syn::Fields::Unnamed(u) => u
            .unnamed
            .iter()
            .enumerate()
            .map(|(i, f)| {
                Ok(FieldDef {
                    rust_name: None,
                    go_name: format!("F{i}"),
                    ty: map_type(&f.ty, Some(self_target), reg)?,
                })
            })
            .collect(),
        syn::Fields::Named(n) => n
            .named
            .iter()
            .map(|f| {
                let rust_name = match &f.ident {
                    Some(id) => id.to_string(),
                    None => return unsupported("unnamed field in named struct", f.span()),
                };
                Ok(FieldDef {
                    go_name: to_go_name(&rust_name),
                    ty: map_type(&f.ty, Some(self_target), reg)?,
                    rust_name: Some(rust_name),
                })
            })
            .collect(),
    }
}

#[derive(Clone)]
pub(crate) struct VariantDef {
    pub(crate) name: String,
    pub(crate) fields: Vec<FieldDef>,
}

#[derive(Clone)]
pub(crate) struct EnumDef {
    pub(crate) rust_name: String,
    pub(crate) go_name: String,
    pub(crate) has_data: bool,
    pub(crate) variants: Vec<VariantDef>,
}

#[derive(Clone)]
pub(crate) struct StructDef {
    pub(crate) rust_name: String,
    pub(crate) go_name: String,
    pub(crate) fields: Vec<FieldDef>,
}

#[derive(Clone)]
pub(crate) struct FnSig {
    pub(crate) self_target: Option<String>,
    pub(crate) rust_name: String,
    pub(crate) go_name: String,
    pub(crate) params: Vec<GoType>,
    pub(crate) rust_params: Vec<String>,
    pub(crate) shared: Vec<bool>,
    pub(crate) ret: Option<GoType>,
    pub(crate) returns_error: bool,
}

pub(crate) fn rust_type_text(ty: &syn::Type) -> String {
    use quote::ToTokens;
    ty.to_token_stream().to_string().replace(' ', "")
}

pub(crate) fn is_shared_borrow(ty: &syn::Type) -> bool {
    match ty {
        syn::Type::Reference(r) => r.mutability.is_none(),
        syn::Type::Paren(p) => is_shared_borrow(&p.elem),
        _ => false,
    }
}

#[derive(Default)]
pub(crate) struct Program {
    pub(crate) consts: Vec<(String, String, GoType)>,
    pub(crate) display_types: Vec<String>,
    pub(crate) error_types: Vec<String>,
    pub(crate) enums: Vec<EnumDef>,
    pub(crate) structs: Vec<StructDef>,
    pub(crate) fns: HashMap<String, FnSig>,
    pub(crate) methods: HashMap<String, FnSig>,
    pub(crate) reg: TypeRegistry,
}

impl Program {
    pub(crate) fn display_method(&self, rust_name: &str) -> Option<&'static str> {
        if !self.display_types.iter().any(|t| t == rust_name) {
            return None;
        }
        if self.error_types.iter().any(|t| t == rust_name) {
            Some("Error")
        } else {
            Some("String")
        }
    }

    pub(crate) fn struct_by_go_name(&self, go_name: &str) -> Option<&StructDef> {
        self.structs.iter().find(|s| s.go_name == go_name)
    }
}

pub(crate) fn fn_sig(
    sig: &syn::Signature,
    self_target: Option<&str>,
    reg: &TypeRegistry,
) -> Result<FnSig> {
    if sig.asyncness.is_some() || sig.unsafety.is_some() {
        return unsupported("async/unsafe fn", sig.span());
    }
    if !sig.generics.params.is_empty() {
        return unsupported("generic fn", sig.span());
    }
    let mut params = Vec::new();
    let mut rust_params = Vec::new();
    let mut shared = Vec::new();
    for input in &sig.inputs {
        if let syn::FnArg::Typed(pt) = input {
            params.push(map_type(&pt.ty, self_target, reg)?);
            rust_params.push(rust_type_text(&pt.ty));
            shared.push(is_shared_borrow(&pt.ty));
        }
    }
    let (ret, returns_error) = match &sig.output {
        syn::ReturnType::Default => (None, false),
        syn::ReturnType::Type(_, t) => (Some(map_type(t, self_target, reg)?), is_result(t)),
    };
    Ok(FnSig {
        self_target: self_target.map(|t| t.to_string()),
        rust_name: sig.ident.to_string(),
        go_name: to_go_name(&sig.ident.to_string()),
        params,
        rust_params,
        shared,
        ret,
        returns_error,
    })
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ImplKind {
    Inherent,
    Display,
    ErrorMarker,
}

pub(crate) fn impl_kind(imp: &syn::ItemImpl) -> Result<ImplKind> {
    let Some((_, path, _)) = &imp.trait_ else {
        return Ok(ImplKind::Inherent);
    };
    let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
    match segs.last().map(|s| s.as_str()) {
        Some("Display") => Ok(ImplKind::Display),
        Some("Error") => Ok(ImplKind::ErrorMarker),
        Some(other) => unsupported(&format!("impl of trait {other}"), imp.span()),
        None => unsupported("impl of unnamed trait", imp.span()),
    }
}

pub(crate) fn impl_target(imp: &syn::ItemImpl) -> Result<String> {
    match &*imp.self_ty {
        syn::Type::Path(p) => match p.path.segments.last() {
            Some(seg) => Ok(seg.ident.to_string()),
            None => unsupported("impl target", imp.span()),
        },
        _ => unsupported("impl target", imp.span()),
    }
}

pub(crate) fn collect(files: &[syn::File]) -> Result<Program> {
    collect_named(files, &[])
}

pub(crate) fn collect_named(files: &[syn::File], names: &[String]) -> Result<Program> {
    let module_of = |i: usize| names.get(i).cloned().unwrap_or_default();
    let items = || {
        files
            .iter()
            .enumerate()
            .flat_map(|(i, f)| f.items.iter().map(move |it| (i, it)))
    };
    let mut enum_entries = Vec::new();
    let mut struct_entries = Vec::new();
    for (_fi, item) in items() {
        match item {
            syn::Item::Enum(e) => {
                let rust_name = e.ident.to_string();
                let go_name = to_go_name(&rust_name);
                let has_data = e
                    .variants
                    .iter()
                    .any(|v| !matches!(v.fields, syn::Fields::Unit));
                enum_entries.push((rust_name, go_name, has_data));
            }
            syn::Item::Struct(s) => {
                let rust_name = s.ident.to_string();
                let go_name = to_go_name(&rust_name);
                struct_entries.push((rust_name, go_name));
            }
            _ => {}
        }
    }
    let reg = TypeRegistry {
        enums: enum_entries,
        structs: struct_entries,
        tuples: Default::default(),
    };

    let mut enums = Vec::new();
    let mut structs = Vec::new();
    for (fi, item) in items() {
        match item {
            syn::Item::Enum(e) => {
                let rust_name = e.ident.to_string();
                let mut variants = Vec::new();
                for v in &e.variants {
                    variants.push(VariantDef {
                        name: v.ident.to_string(),
                        fields: field_defs(&v.fields, &rust_name, &reg)
                            .map_err(|e| e.in_module(&module_of(fi)))?,
                    });
                }
                let has_data = variants.iter().any(|v| !v.fields.is_empty());
                enums.push(EnumDef {
                    go_name: to_go_name(&rust_name),
                    rust_name,
                    has_data,
                    variants,
                });
            }
            syn::Item::Struct(s) => {
                let rust_name = s.ident.to_string();
                structs.push(StructDef {
                    go_name: to_go_name(&rust_name),
                    fields: field_defs(&s.fields, &rust_name, &reg)
                        .map_err(|e| e.in_module(&module_of(fi)))?,
                    rust_name,
                });
            }
            _ => {}
        }
    }

    let mut fns = HashMap::new();
    let mut methods = HashMap::new();
    let mut consts: Vec<(String, String, GoType)> = Vec::new();
    let mut display_types: Vec<String> = Vec::new();
    let mut error_types: Vec<String> = Vec::new();
    for (fi, item) in items() {
        match item {
            syn::Item::Const(c) => {
                let name = c.ident.to_string();
                let ty = map_type(&c.ty, None, &reg).map_err(|e| e.in_module(&module_of(fi)))?;
                consts.push((name.clone(), to_go_name(&name), ty));
            }
            syn::Item::Fn(f) => {
                fns.insert(
                    f.sig.ident.to_string(),
                    fn_sig(&f.sig, None, &reg).map_err(|e| e.in_module(&module_of(fi)))?,
                );
            }
            syn::Item::Impl(imp) => {
                let target = impl_target(imp).map_err(|e| e.in_module(&module_of(fi)))?;
                match impl_kind(imp).map_err(|e| e.in_module(&module_of(fi)))? {
                    ImplKind::ErrorMarker => {
                        error_types.push(target);
                        continue;
                    }
                    ImplKind::Display => {
                        display_types.push(target);
                        continue;
                    }
                    ImplKind::Inherent => {}
                }
                for ii in &imp.items {
                    match ii {
                        syn::ImplItem::Fn(m) => {
                            let mut sig = fn_sig(&m.sig, Some(&target), &reg)?;
                            let name = m.sig.ident.to_string();
                            if m.sig.receiver().is_some() {
                                methods.insert(name, sig);
                            } else {
                                sig.go_name =
                                    format!("{}{}", to_go_name(&target), to_go_name(&name));
                                fns.insert(format!("{target}::{name}"), sig);
                            }
                        }
                        syn::ImplItem::Const(c) => {
                            let name = c.ident.to_string();
                            let ty = map_type(&c.ty, Some(&target), &reg)
                                .map_err(|e| e.in_module(&module_of(fi)))?;
                            consts.push((
                                format!("{target}::{name}"),
                                format!("{}{}", to_go_name(&target), to_go_name(&name)),
                                ty,
                            ));
                        }
                        other => {
                            return unsupported("impl item", other.span())
                                .map_err(|e| e.in_module(&module_of(fi)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(Program {
        consts,
        display_types,
        error_types,
        enums,
        structs,
        fns,
        methods,
        reg,
    })
}

pub(crate) fn path_last_is(path: &syn::Path, name: &str) -> bool {
    path.segments.last().is_some_and(|s| s.ident == name)
}

pub(crate) fn last_ident(path: &syn::Path) -> String {
    path.segments
        .last()
        .map(|s| s.ident.to_string())
        .unwrap_or_default()
}

pub(crate) fn peel_parens(e: &syn::Expr) -> &syn::Expr {
    match e {
        syn::Expr::Paren(p) => peel_parens(&p.expr),
        other => other,
    }
}

pub(crate) fn peel_ref_pat(p: &syn::Pat) -> &syn::Pat {
    match p {
        syn::Pat::Reference(r) => peel_ref_pat(&r.pat),
        syn::Pat::Paren(x) => peel_ref_pat(&x.pat),
        other => other,
    }
}

pub(crate) fn pat_ident_raw(p: &syn::Pat) -> Result<String> {
    match p {
        syn::Pat::Ident(pi) => Ok(pi.ident.to_string()),
        _ => unsupported("pattern (expected identifier)", p.span()),
    }
}

pub(crate) fn is_none_pat(p: &syn::Pat) -> bool {
    match p {
        syn::Pat::Wild(_) => true,
        syn::Pat::Ident(pi) => pi.ident == "None",
        syn::Pat::Path(pp) => path_last_is(&pp.path, "None"),
        syn::Pat::TupleStruct(ts) => path_last_is(&ts.path, "Err"),
        _ => false,
    }
}

pub(crate) fn some_inner_pat(pat: &syn::Pat) -> Result<&syn::Pat> {
    if let syn::Pat::TupleStruct(ts) = pat {
        if path_last_is(&ts.path, "Some") {
            if let Some(inner) = ts.elems.first() {
                return Ok(peel_ref_pat(inner));
            }
        }
    }
    unsupported("pattern (expected Some(x))", pat.span())
}

pub(crate) fn some_bind_ident(arm: &syn::Arm) -> Result<String> {
    if let syn::Pat::TupleStruct(ts) = &arm.pat {
        if let Some(first) = ts.elems.first() {
            return pat_ident_raw(peel_ref_pat(first));
        }
    }
    unsupported("Some pattern binding", arm.pat.span())
}

pub(crate) fn tuple2_binds(pat: &syn::Pat) -> Result<(String, String)> {
    if let syn::Pat::TupleStruct(ts) = pat {
        if path_last_is(&ts.path, "Some") {
            if let Some(syn::Pat::Tuple(t)) = ts.elems.first() {
                if t.elems.len() == 2 {
                    return Ok((pat_ident_raw(&t.elems[0])?, pat_ident_raw(&t.elems[1])?));
                }
            }
        }
    }
    unsupported("pattern (expected Some((a, b)))", pat.span())
}

pub(crate) fn tuple_elems(e: &syn::Expr) -> Result<Vec<&syn::Expr>> {
    match e {
        syn::Expr::Tuple(t) => Ok(t.elems.iter().collect()),
        syn::Expr::Paren(p) => tuple_elems(&p.expr),
        _ => unsupported("expression (expected tuple)", e.span()),
    }
}

pub(crate) fn is_path_ident(e: &syn::Expr, name: &str) -> bool {
    matches!(e, syn::Expr::Path(p) if p.path.is_ident(name))
}

pub(crate) struct IdentCollector(HashSet<String>);

impl<'ast> Visit<'ast> for IdentCollector {
    fn visit_ident(&mut self, i: &'ast proc_macro2::Ident) {
        self.0.insert(i.to_string());
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        collect_token_idents(&mut self.0, m.tokens.clone());
    }
}

pub(crate) fn collect_token_idents(set: &mut HashSet<String>, ts: TokenStream) {
    for tt in ts {
        match tt {
            TokenTree::Ident(i) => {
                set.insert(i.to_string());
            }
            TokenTree::Group(g) => collect_token_idents(set, g.stream()),
            TokenTree::Literal(l) => {
                if let Ok(sl) = syn::parse_str::<syn::LitStr>(&l.to_string()) {
                    collect_format_captures(set, &sl.value());
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn collect_format_captures(set: &mut HashSet<String>, s: &str) {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '{' {
            if chars.get(i + 1) == Some(&'{') {
                i += 2;
                continue;
            }
            let Some(off) = chars[i..].iter().position(|&c| c == '}') else {
                break;
            };
            let name: String = chars[i + 1..i + off].iter().collect();
            let name = name.split(':').next().unwrap_or("").to_string();
            if !name.is_empty()
                && name
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphabetic() || c == '_')
                && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            {
                set.insert(name);
            }
            i += off + 1;
            continue;
        }
        i += 1;
    }
}

pub(crate) fn idents_in_expr(e: &syn::Expr) -> HashSet<String> {
    let mut c = IdentCollector(HashSet::new());
    c.visit_expr(e);
    c.0
}

#[derive(Clone)]
pub(crate) enum Sink {
    Tail,
    Assign(String),
    Discard,
}

pub(crate) static EMPTY_FNS: std::sync::LazyLock<HashMap<String, FnSig>> =
    std::sync::LazyLock::new(HashMap::new);

pub(crate) struct Emitter<'a> {
    pub(crate) ctx: &'a Program,
    pub(crate) extra_fns: &'a HashMap<String, FnSig>,
    pub(crate) self_enum: Option<&'a EnumDef>,
    pub(crate) ret: Option<GoType>,
    pub(crate) returns_error: bool,
    pub(crate) scopes: Vec<HashMap<String, GoType>>,
    pub(crate) out: String,
    pub(crate) prelude: Vec<(usize, String)>,
    pub(crate) tmp_counter: usize,
    pub(crate) substitutions: Vec<Substitution>,
    pub(crate) aliases: HashMap<String, String>,
    pub(crate) vec_elems: HashMap<String, GoType>,
    pub(crate) probe_depth: usize,
    pub(crate) assign_types: HashMap<String, GoType>,
    pub(crate) result_errs: HashMap<String, String>,
    pub(crate) untranslatable: &'a [(String, String)],
}

impl<'a> Emitter<'a> {
    pub(crate) fn detached(ctx: &'a Program) -> Self {
        Emitter {
            ctx,
            extra_fns: &EMPTY_FNS,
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
            untranslatable: &[],
        }
    }

    pub(crate) fn push(&mut self, indent: usize, line: &str) {
        if !self.prelude.is_empty() {
            for (rel, text) in std::mem::take(&mut self.prelude) {
                self.write_line(indent + rel, &text);
            }
        }
        self.write_line(indent, line);
    }

    pub(crate) fn write_line(&mut self, indent: usize, line: &str) {
        for _ in 0..indent {
            self.out.push('\t');
        }
        self.out.push_str(line);
        self.out.push('\n');
    }

    pub(crate) fn pre(&mut self, rel: usize, line: String) {
        self.prelude.push((rel, line));
    }

    pub(crate) fn tmp(&mut self, base: &str) -> String {
        self.tmp_counter += 1;
        format!("{base}{}", self.tmp_counter)
    }

    pub(crate) fn probe_type(
        &mut self,
        e: &syn::Expr,
        expected: Option<&GoType>,
    ) -> Result<GoType> {
        let saved_prelude = std::mem::take(&mut self.prelude);
        let saved_counter = self.tmp_counter;
        let result = self.expr(e, expected);
        self.prelude = saved_prelude;
        self.tmp_counter = saved_counter;
        result.map(|(_, t)| t)
    }

    pub(crate) fn expr_nested(
        &mut self,
        e: &syn::Expr,
        expected: Option<&GoType>,
        rel: usize,
    ) -> Result<(String, GoType)> {
        let saved = std::mem::take(&mut self.prelude);
        let (code, ty) = self.expr(e, expected)?;
        let inner = std::mem::replace(&mut self.prelude, saved);
        for (r, line) in inner {
            self.pre(rel + r, line);
        }
        Ok((code, ty))
    }

    pub(crate) fn lookup(&self, name: &str) -> Option<GoType> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    pub(crate) fn bind(&mut self, name: &str, ty: GoType) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), ty);
        }
    }

    pub(crate) fn fresh(&self, base: &str) -> String {
        if self.lookup(base).is_none() {
            return base.to_string();
        }
        let mut n = 2;
        loop {
            let cand = format!("{base}{n}");
            if self.lookup(&cand).is_none() {
                return cand;
            }
            n += 1;
        }
    }

    pub(crate) fn self_rust_name(&self) -> Option<&str> {
        self.self_enum.map(|e| e.rust_name.as_str())
    }

    pub(crate) fn sig_of_path(&self, path: &syn::Path) -> Option<FnSig> {
        let segs: Vec<String> = path.segments.iter().map(|s| s.ident.to_string()).collect();
        let last = segs.last()?.clone();
        if segs.len() >= 2 {
            let owner = if segs[segs.len() - 2] == "Self" {
                self.self_enum.map(|e| e.rust_name.clone())?
            } else {
                segs[segs.len() - 2].clone()
            };
            if let Some(sig) = self.sig_of_fn(&format!("{owner}::{last}")) {
                return Some(sig.clone());
            }
        }
        self.sig_of_fn(&last).cloned()
    }

    pub(crate) fn sig_of_fn(&self, name: &str) -> Option<&FnSig> {
        self.ctx.fns.get(name).or_else(|| self.extra_fns.get(name))
    }

    pub(crate) fn resolve_variant(&self, segs: &[String]) -> Option<(&'a EnumDef, &'a VariantDef)> {
        let variant = segs.last()?;
        let owner = if segs.len() >= 2 && segs[0] == "Self" {
            self.self_enum?
        } else if segs.len() >= 2 {
            self.ctx.enums.iter().find(|e| e.rust_name == segs[0])?
        } else {
            return None;
        };
        let vdef = owner.variants.iter().find(|v| &v.name == variant)?;
        Some((owner, vdef))
    }

    pub(crate) fn sink_expected(&self, sink: &Sink) -> Option<GoType> {
        match sink {
            Sink::Tail => self.ret.clone(),
            Sink::Assign(name) => self
                .assign_types
                .get(name)
                .cloned()
                .or_else(|| self.lookup(name)),
            Sink::Discard => None,
        }
    }

    pub(crate) fn apply_sink(&mut self, sink: &Sink, code: &str, indent: usize) {
        match sink {
            Sink::Tail if self.returns_error => self.push(indent, &format!("return {code}, nil")),
            Sink::Tail => self.push(indent, &format!("return {code}")),
            Sink::Assign(name) => {
                let name = name.clone();
                self.push(indent, &format!("{name} = {code}"));
            }
            Sink::Discard => {}
        }
    }
}
