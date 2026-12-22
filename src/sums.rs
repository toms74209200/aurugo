use std::collections::{HashMap, HashSet};

use syn::Token;
use syn::spanned::Spanned;

use crate::TranspileError;
use crate::contract::*;
use crate::gotype::GoType;
use crate::products::*;

pub(crate) fn emit_enum(out: &mut String, en: &EnumDef, display: Option<&str>) {
    if en.has_data {
        let extra = match display {
            Some(m) => format!("\n\t{m}() string"),
            None => String::new(),
        };
        out.push_str(&format!(
            "type {0} interface {{\n\tis{0}(){1}\n}}\n\n",
            en.go_name, extra
        ));
        for v in &en.variants {
            let vname = format!("{}{}", en.go_name, v.name);
            if v.fields.is_empty() {
                out.push_str(&format!("type {vname} struct{{}}\n"));
            } else {
                out.push_str(&format!("type {vname} struct {{\n"));
                out.push_str(&render_fields(&v.fields));
                out.push_str("}\n");
            }
            out.push_str(&format!("\nfunc ({vname}) is{}() {{}}\n\n", en.go_name));
        }
    } else {
        out.push_str(&format!("type {} int\n\nconst (\n", en.go_name));
        for (i, v) in en.variants.iter().enumerate() {
            if i == 0 {
                out.push_str(&format!("\t{0}{1} {0} = iota\n", en.go_name, v.name));
            } else {
                out.push_str(&format!("\t{}{}\n", en.go_name, v.name));
            }
        }
        out.push_str(")\n\n");
    }
}

pub(crate) struct MatchesArgs {
    pub(crate) scrutinee: syn::Expr,
    pub(crate) pat: syn::Pat,
    pub(crate) guard: Option<syn::Expr>,
}

impl syn::parse::Parse for MatchesArgs {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let scrutinee: syn::Expr = input.parse()?;
        input.parse::<Token![,]>()?;
        let pat = syn::Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        Ok(MatchesArgs {
            scrutinee,
            pat,
            guard,
        })
    }
}

impl<'a> Emitter<'a> {
    pub(crate) fn type_chain(
        &mut self,
        m: &syn::ExprMatch,
        scrut: &str,
        en: &'a EnumDef,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let held = self.tmp("sc");
        self.push(indent, &format!("{held} := {scrut}"));
        self.bind(&held, GoType::Interface(en.go_name.clone()));
        let mut opened = 0;
        let mut wildcard: Option<&syn::Expr> = None;
        for arm in &m.arms {
            if matches!(arm.pat, syn::Pat::Wild(_)) {
                wildcard = Some(&arm.body);
                continue;
            }
            let (variant, binds) = match &arm.pat {
                syn::Pat::Path(pp) => (last_ident(&pp.path), Vec::new()),
                syn::Pat::TupleStruct(ts) => {
                    let mut b = Vec::new();
                    for (i, p) in ts.elems.iter().enumerate() {
                        match peel_ref_pat(p) {
                            syn::Pat::Lit(_) | syn::Pat::Wild(_) => {}
                            other => b.push((i.to_string(), pat_ident_raw(other)?)),
                        }
                    }
                    (last_ident(&ts.path), b)
                }
                syn::Pat::Struct(ps) => {
                    let mut b = Vec::new();
                    for f in &ps.fields {
                        let key = match &f.member {
                            syn::Member::Named(id) => id.to_string(),
                            syn::Member::Unnamed(i) => i.index.to_string(),
                        };
                        b.push((key, pat_ident_raw(&f.pat)?));
                    }
                    (last_ident(&ps.path), b)
                }
                other => return unsupported("guarded match pattern", other.span()),
            };
            let vdef = match en.variants.iter().find(|v| v.name == variant) {
                Some(v) => v.clone(),
                None => return unsupported(&format!("variant {variant}"), arm.pat.span()),
            };
            let used_binds: Vec<&(String, String)> = {
                let used = idents_in_expr(&arm.body);
                binds.iter().filter(|(_, raw)| used.contains(raw)).collect()
            };
            let needs_value = !used_binds.is_empty()
                || arm.guard.is_some()
                || matches!(&arm.pat, syn::Pat::TupleStruct(ts)
                    if ts.elems.iter().any(|p| matches!(peel_ref_pat(p), syn::Pat::Lit(_))));
            let tv = if needs_value {
                self.tmp("tv")
            } else {
                "_".to_string()
            };
            let ok = self.tmp("ok");
            self.scopes.push(HashMap::new());
            for (key, raw) in &binds {
                let fdef = vdef.fields.iter().find(|d| {
                    d.rust_name.as_deref() == Some(key.as_str()) || d.go_name == format!("F{key}")
                });
                let fdef = match fdef {
                    Some(d) => d.clone(),
                    None => return unsupported(&format!("field {key}"), arm.pat.span()),
                };
                let name = go_keyword_escape(raw);
                self.aliases
                    .insert(name.clone(), format!("{tv}.{}", fdef.go_name));
                self.bind(&name, fdef.ty);
            }
            let mut conditions: Vec<String> = Vec::new();
            if let syn::Pat::TupleStruct(ts) = &arm.pat {
                for (i, p) in ts.elems.iter().enumerate() {
                    if let syn::Pat::Lit(pl) = peel_ref_pat(p) {
                        let fdef = vdef.fields.get(i).cloned();
                        let fdef = match fdef {
                            Some(d) => d,
                            None => return unsupported("variant arity", arm.pat.span()),
                        };
                        let (lit, _) = self.lit_expr(&pl.lit, Some(&fdef.ty))?;
                        conditions.push(format!("{tv}.{} == {lit}", fdef.go_name));
                    }
                }
            }
            if let Some((_, g)) = &arm.guard {
                let (code, _) = self.expr(g, Some(&GoType::Bool))?;
                conditions.push(code);
            }
            let guard = if conditions.is_empty() {
                String::new()
            } else {
                format!(" && ({})", conditions.join(" && "))
            };
            for (_, raw) in &binds {
                self.aliases.remove(&go_keyword_escape(raw));
            }
            self.scopes.pop();
            let prefix = if opened == 0 { "if" } else { "} else if" };
            self.push(
                indent,
                &format!(
                    "{prefix} {tv}, {ok} := {held}.({}{variant}); {ok}{guard} {{",
                    en.go_name
                ),
            );
            opened += 1;
            self.scopes.push(HashMap::new());
            for (key, raw) in &binds {
                if !idents_in_expr(&arm.body).contains(raw) {
                    continue;
                }
                let fdef = vdef
                    .fields
                    .iter()
                    .find(|d| {
                        d.rust_name.as_deref() == Some(key.as_str())
                            || d.go_name == format!("F{key}")
                    })
                    .cloned();
                if let Some(fdef) = fdef {
                    let name = go_keyword_escape(raw);
                    self.push(indent + 1, &format!("{name} := {tv}.{}", fdef.go_name));
                    self.bind(&name, fdef.ty);
                }
            }
            self.arm_body(&arm.body, indent + 1, sink)?;
            self.scopes.pop();
        }
        match wildcard {
            Some(body) => {
                if opened == 0 {
                    self.arm_body(body, indent, sink)?;
                } else {
                    self.push(indent, "} else {");
                    self.arm_body(body, indent + 1, sink)?;
                    self.push(indent, "}");
                }
            }
            None => {
                if opened > 0 {
                    self.push(indent, "} else {");
                    self.push(indent + 1, "panic(\"unreachable\")");
                    self.push(indent, "}");
                }
            }
        }
        Ok(())
    }

    pub(crate) fn matches_tuple(
        &mut self,
        scrut: &syn::ExprTuple,
        pat: &syn::PatTuple,
        guard: Option<&syn::Expr>,
    ) -> Result<Option<(String, Vec<String>)>> {
        if scrut.elems.len() != pat.elems.len() {
            return unsupported("matches! tuple arity", pat.span());
        }
        let mut conds = Vec::new();
        for (e, p) in scrut.elems.iter().zip(&pat.elems) {
            let (code, ty) = self.expr(e, None)?;
            let base = match &ty {
                GoType::Pointer(t) => (**t).clone(),
                other => other.clone(),
            };
            let held = self.tmp("mt");
            self.pre(0, format!("{held} := {code}"));
            self.bind(&held, ty.clone());
            match peel_ref_pat(p) {
                syn::Pat::TupleStruct(ts) if path_last_is(&ts.path, "Some") => {
                    conds.push(format!("{held} != nil"));
                    if let Some(inner) = ts.elems.first() {
                        if let syn::Pat::Ident(pi) = peel_ref_pat(inner) {
                            let name = go_keyword_escape(&pi.ident.to_string());
                            self.pre(0, format!("var {name} {}", base.render()));
                            self.pre(0, format!("if {held} != nil {{"));
                            self.pre(1, format!("{name} = *{held}"));
                            self.pre(0, "}".to_string());
                            self.bind(&name, base.clone());
                        }
                    }
                }
                p if is_none_pat(p) && !matches!(p, syn::Pat::Wild(_)) => {
                    conds.push(format!("{held} == nil"));
                }
                syn::Pat::Wild(_) => {}
                other => return unsupported("matches! tuple element", other.span()),
            }
        }
        if let Some(g) = guard {
            let (code, _) = self.expr(g, Some(&GoType::Bool))?;
            conds.push(format!("({code})"));
        }
        if conds.is_empty() {
            return Ok(Some(("true".to_string(), Vec::new())));
        }
        Ok(Some((conds.join(" && "), Vec::new())))
    }

    pub(crate) fn matches_result(
        &mut self,
        arm: &MatchesArgs,
        want_err: bool,
    ) -> Result<Option<(String, Vec<String>)>> {
        let syn::Expr::Call(c) = peel_parens(&arm.scrutinee) else {
            return Ok(None);
        };
        let syn::Expr::Path(p) = &*c.func else {
            return Ok(None);
        };
        let Some(sig) = self.sig_of_path(&p.path) else {
            return Ok(None);
        };
        if !sig.returns_error {
            return Ok(None);
        }
        let mut args = Vec::new();
        for (i, a) in c.args.iter().enumerate() {
            let (code, _) = self.expr(a, sig.params.get(i))?;
            args.push(code);
        }
        let got = self.tmp("got");
        let err = self.tmp("err");
        self.pre(
            0,
            format!("{got}, {err} := {}({})", sig.go_name, args.join(", ")),
        );
        self.pre(0, format!("_ = {got}"));
        if let Some(t) = &sig.ret {
            self.bind(&got, t.clone());
        }
        let cmp = if want_err { "!=" } else { "==" };
        Ok(Some((format!("{err} {cmp} nil"), Vec::new())))
    }

    pub(crate) fn let_else_variant(
        &mut self,
        pat: &syn::Pat,
        init_expr: &syn::Expr,
        diverge: &syn::Expr,
        indent: usize,
    ) -> Result<()> {
        let (code, ty) = self.expr(init_expr, None)?;
        let go_name = match &ty {
            GoType::Interface(n) => n.clone(),
            _ => return unsupported("let-else on non-enum value", init_expr.span()),
        };
        let path = match pat {
            syn::Pat::Struct(ps) => &ps.path,
            syn::Pat::TupleStruct(ts) => &ts.path,
            _ => return unsupported("let-else pattern", pat.span()),
        };
        let variant = last_ident(path);
        let vdef = match self
            .ctx
            .enums
            .iter()
            .find(|e| e.go_name == go_name)
            .and_then(|e| e.variants.iter().find(|v| v.name == variant))
        {
            Some(v) => v.clone(),
            None => return unsupported(&format!("variant {variant}"), pat.span()),
        };
        let tmp = self.tmp("tv");
        let ok = self.tmp("ok");
        self.push(
            indent,
            &format!("{tmp}, {ok} := {code}.({go_name}{variant})"),
        );
        self.push(indent, &format!("if !{ok} {{"));
        match diverge {
            syn::Expr::Block(b) => self.block(&b.block, indent + 1, &Sink::Discard)?,
            other => return unsupported("let-else diverge form", other.span()),
        }
        self.push(indent, "}");
        // Bind the pattern's names to the variant's fields.
        let binds: Vec<(String, String)> = match pat {
            syn::Pat::Struct(ps) => ps
                .fields
                .iter()
                .map(|f| {
                    let key = match &f.member {
                        syn::Member::Named(id) => id.to_string(),
                        syn::Member::Unnamed(i) => i.index.to_string(),
                    };
                    Ok((key, pat_ident_raw(&f.pat)?))
                })
                .collect::<Result<_>>()?,
            syn::Pat::TupleStruct(ts) => ts
                .elems
                .iter()
                .enumerate()
                .map(|(i, p)| Ok((i.to_string(), pat_ident_raw(p)?)))
                .collect::<Result<_>>()?,
            _ => Vec::new(),
        };
        for (key, raw) in binds {
            let fdef = match vdef.fields.iter().find(|d| {
                d.rust_name.as_deref() == Some(key.as_str()) || d.go_name == format!("F{key}")
            }) {
                Some(d) => d.clone(),
                None => return unsupported(&format!("field {key}"), pat.span()),
            };
            let name = go_keyword_escape(&raw);
            self.push(indent, &format!("{name} := {tmp}.{}", fdef.go_name));
            self.bind(&name, fdef.ty);
        }
        Ok(())
    }

    pub(crate) fn matches_condition(
        &mut self,
        e: &syn::Expr,
    ) -> Result<Option<(String, Vec<String>)>> {
        let syn::Expr::Macro(m) = e else {
            return Ok(None);
        };
        if last_ident(&m.mac.path) != "matches" {
            return Ok(None);
        }
        let arm: MatchesArgs = m.mac.parse_body().map_err(TranspileError::Parse)?;
        if let syn::Pat::TupleStruct(ts) = &arm.pat {
            let head = last_ident(&ts.path);
            if head == "Ok" || head == "Err" {
                return self.matches_result(&arm, head == "Err");
            }
        }
        if let (syn::Expr::Tuple(scrut), syn::Pat::Tuple(pt)) = (&arm.scrutinee, &arm.pat) {
            return self.matches_tuple(scrut, pt, arm.guard.as_ref());
        }
        let (code, ty) = self.expr(&arm.scrutinee, None)?;
        let GoType::Interface(go_name) = &ty else {
            return Ok(None);
        };
        let path = match &arm.pat {
            syn::Pat::Struct(ps) => &ps.path,
            syn::Pat::TupleStruct(ts) => &ts.path,
            syn::Pat::Path(pp) => &pp.path,
            _ => return Ok(None),
        };
        let variant = last_ident(path);
        let vdef = match self
            .ctx
            .enums
            .iter()
            .find(|en| &en.go_name == go_name)
            .and_then(|en| en.variants.iter().find(|v| v.name == variant))
        {
            Some(v) => v.clone(),
            None => return unsupported(&format!("variant {variant}"), arm.pat.span()),
        };
        let binds: Vec<(String, String)> = match &arm.pat {
            syn::Pat::Struct(ps) => ps
                .fields
                .iter()
                .map(|f| {
                    let key = match &f.member {
                        syn::Member::Named(id) => id.to_string(),
                        syn::Member::Unnamed(i) => i.index.to_string(),
                    };
                    Ok((key, pat_ident_raw(&f.pat)?))
                })
                .collect::<Result<_>>()?,
            syn::Pat::TupleStruct(ts) => ts
                .elems
                .iter()
                .enumerate()
                .map(|(i, p)| Ok((i.to_string(), pat_ident_raw(p)?)))
                .collect::<Result<_>>()?,
            _ => Vec::new(),
        };
        // Only fields the guard actually reads need to be bound; without a
        // guard the assertion result alone is the condition.
        let used = match &arm.guard {
            Some(g) => idents_in_expr(g),
            None => HashSet::new(),
        };
        let needed: Vec<(String, String)> = binds
            .into_iter()
            .filter(|(_, raw)| used.contains(raw))
            .collect();
        let ok = self.tmp("ok");
        let tmp = if needed.is_empty() {
            "_".to_string()
        } else {
            self.tmp("tv")
        };
        self.pre(0, format!("{tmp}, {ok} := {code}.({go_name}{variant})"));
        for (key, raw) in needed {
            let fdef = match vdef.fields.iter().find(|d| {
                d.rust_name.as_deref() == Some(key.as_str()) || d.go_name == format!("F{key}")
            }) {
                Some(d) => d.clone(),
                None => return unsupported(&format!("field {key}"), arm.pat.span()),
            };
            let nm = go_keyword_escape(&raw);
            self.pre(0, format!("{nm} := {tmp}.{}", fdef.go_name));
            self.bind(&nm, fdef.ty);
        }
        let cond = match &arm.guard {
            Some(g) => {
                let (gc, _) = self.expr(g, Some(&GoType::Bool))?;
                format!("{ok} && ({gc})")
            }
            None => ok,
        };
        Ok(Some((cond, Vec::new())))
    }
}

#[cfg(test)]
mod tests {
    use crate::transpile;

    fn code(src: &str) -> String {
        transpile(src).unwrap().code
    }

    #[test]
    fn enum_without_data_becomes_int_constants() {
        let go = code("enum Color { Red, Green, Blue }");
        assert!(go.contains("type Color int"));
        assert!(go.contains("ColorRed Color = iota"));
    }

    #[test]
    fn enum_with_data_becomes_sealed_interface() {
        let go = code("enum Expr { Lit(u64), Add(String, String) }");
        assert!(go.contains("type Expr interface {"));
        assert!(go.contains("isExpr()"));
        assert!(go.contains("type ExprLit struct {"));
        assert!(go.contains("F0 uint64"));
    }

    #[test]
    fn struct_variant_fields_keep_their_names() {
        let go = code("pub enum Cmd { Shell { name: Option<String> }, Help }");
        assert!(go.contains("type CmdShell struct {"));
        assert!(go.contains("Name *string"));
    }

    #[test]
    fn match_on_variants_dispatches_on_the_concrete_type_and_is_sealed() {
        let go = code(
            "enum E { A(String), B }\nimpl E { fn s(&self) -> String { match self { Self::A(x) => x.to_string(), Self::B => String::new() } } }",
        );
        assert!(go.contains(".(EA)"), "got: {go}");
        assert!(go.contains(".(EB)"), "got: {go}");
        assert!(go.contains("panic(\"unreachable\")"), "got: {go}");
    }
}
