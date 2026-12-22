use std::collections::HashMap;

use proc_macro2::Span;
use syn::spanned::Spanned;

use crate::contract::*;
use crate::gotype::GoType;

pub(crate) fn split_option_arms(arms: &[syn::Arm], span: Span) -> Result<(&syn::Arm, &syn::Arm)> {
    let some = arms.iter().find(|a| {
        matches!(&a.pat, syn::Pat::TupleStruct(ts)
            if path_last_is(&ts.path, "Some") || path_last_is(&ts.path, "Ok"))
    });
    let none = arms.iter().find(|a| is_none_pat(&a.pat));
    match (some, none) {
        (Some(s), Some(n)) => Ok((s, n)),
        _ => unsupported("match arms (expected Some/None)", span),
    }
}

impl<'a> Emitter<'a> {
    pub(crate) fn try_combinator(
        &mut self,
        mc: &syn::ExprMethodCall,
        method: &str,
    ) -> Result<Option<(String, GoType)>> {
        if !matches!(
            method,
            "map" | "and_then" | "or_else" | "filter" | "unwrap_or_else" | "unwrap_or"
        ) {
            return Ok(None);
        }
        let recv_ty = self.probe_type(&mc.receiver, None)?;
        let inner_ty = match &recv_ty {
            GoType::Pointer(t) => (**t).clone(),
            GoType::Interface(_) => recv_ty.clone(),
            _ => return Ok(None),
        };
        let path_arg = match mc.args.first() {
            Some(syn::Expr::Path(p)) if method == "map" || method == "and_then" => Some(p.clone()),
            _ => None,
        };
        let closure = match mc.args.first() {
            Some(syn::Expr::Closure(c)) => Some(c),
            Some(_) if method == "unwrap_or" => None,
            Some(syn::Expr::Path(_)) if path_arg.is_some() => None,
            _ => return Ok(None),
        };
        if let Some(path) = path_arg {
            let is_ptr = matches!(recv_ty, GoType::Pointer(_));
            let (recv_code, _) = self.expr(&mc.receiver, None)?;
            let opt = self.tmp("opt");
            self.pre(0, format!("{opt} := {recv_code}"));
            let arg = if is_ptr {
                format!("*{opt}")
            } else {
                opt.clone()
            };
            let call = syn::parse_quote!(#path(__ARG__));
            let probe_scope = self.scopes.len();
            self.scopes.push(HashMap::new());
            self.bind("__ARG__", inner_ty.clone());
            let (rendered, body_ty) = self.expr(&call, None)?;
            self.scopes.pop();
            debug_assert_eq!(self.scopes.len(), probe_scope);
            let result_ty = if method == "map" && body_ty.option_needs_pointer() {
                GoType::Pointer(Box::new(body_ty.clone()))
            } else {
                body_ty.clone()
            };
            let out = self.tmp("mapped");
            self.pre(0, format!("var {out} {}", result_ty.render()));
            self.pre(0, format!("if {opt} != nil {{"));
            let applied = rendered.replace("__ARG__", &arg);
            if method == "map" && result_ty != body_ty {
                let v = self.tmp("v");
                self.pre(1, format!("{v} := {applied}"));
                self.pre(1, format!("{out} = &{v}"));
            } else {
                self.pre(1, format!("{out} = {applied}"));
            }
            self.pre(0, "}".to_string());
            return Ok(Some((out, result_ty)));
        }
        let is_ptr = matches!(recv_ty, GoType::Pointer(_));
        let (recv, _) = self.expr(&mc.receiver, None)?;

        fn bind_param(
            em: &mut Emitter<'_>,
            c: &syn::ExprClosure,
            inner_ty: &GoType,
            value: &str,
            rel: usize,
        ) -> Result<Option<String>> {
            let pat = match c.inputs.first() {
                Some(p) => p,
                None => return Ok(None),
            };
            if let (syn::Pat::Tuple(pt), GoType::Tuple(elems)) = (pat, inner_ty) {
                if pt.elems.len() != elems.len() {
                    return unsupported("closure tuple arity", pat.span());
                }
                let tmp = em.tmp("t");
                em.pre(rel, format!("{tmp} := {value}"));
                for (i, p) in pt.elems.iter().enumerate() {
                    if matches!(p, syn::Pat::Wild(_)) {
                        continue;
                    }
                    let name = go_keyword_escape(&pat_ident_raw(p)?);
                    em.pre(rel, format!("{name} := {tmp}.F{i}"));
                    em.bind(&name, elems[i].clone());
                }
                return Ok(Some(tmp));
            }
            let name = go_keyword_escape(&pat_ident_raw(peel_ref_pat(pat))?);
            em.pre(rel, format!("{name} := {value}"));
            em.bind(&name, inner_ty.clone());
            Ok(Some(name))
        }

        match method {
            "map" | "and_then" => {
                let closure = match closure {
                    Some(c) => c,
                    None => return Ok(None),
                };
                let opt = self.tmp("opt");
                self.pre(0, format!("{opt} := {recv}"));
                self.scopes.push(HashMap::new());
                let is_tuple_pat = matches!(closure.inputs.first(), Some(syn::Pat::Tuple(_)));
                let payload = if is_ptr {
                    format!("*{opt}")
                } else {
                    opt.clone()
                };
                let saved = std::mem::take(&mut self.prelude);
                let bind_result = bind_param(self, closure, &inner_ty, &payload, 1);
                self.prelude = saved;
                bind_result?;
                let raw_param = closure
                    .inputs
                    .first()
                    .and_then(|p| pat_ident_raw(peel_ref_pat(p)).ok());
                let uses_param = is_tuple_pat
                    || raw_param
                        .as_ref()
                        .is_some_and(|p| idents_in_expr(&closure.body).contains(p));
                let body_ty = self.probe_type(&closure.body, None)?;
                let result_ty = if method == "map" {
                    if body_ty.option_needs_pointer() {
                        GoType::Pointer(Box::new(body_ty.clone()))
                    } else {
                        body_ty.clone()
                    }
                } else {
                    body_ty.clone()
                };
                let out = self.tmp("mapped");
                self.pre(0, format!("var {out} {}", result_ty.render()));
                self.pre(0, format!("if {opt} != nil {{"));
                if uses_param {
                    bind_param(self, closure, &inner_ty, &payload, 1)?;
                }
                let (body, _) = self.expr_nested(&closure.body, None, 1)?;
                if method == "map" && result_ty != body_ty {
                    let val = self.tmp("v");
                    self.pre(1, format!("{val} := {body}"));
                    self.pre(1, format!("{out} = &{val}"));
                } else {
                    self.pre(1, format!("{out} = {body}"));
                }
                self.pre(0, "}".to_string());
                self.scopes.pop();
                Ok(Some((out, result_ty)))
            }
            "or_else" => {
                let closure = match closure {
                    Some(c) => c,
                    None => return Ok(None),
                };
                let out = self.tmp("orElse");
                self.pre(0, format!("{out} := {recv}"));
                self.pre(0, format!("if {out} == nil {{"));
                let (body, _) = self.expr_nested(&closure.body, Some(&recv_ty), 1)?;
                self.pre(1, format!("{out} = {body}"));
                self.pre(0, "}".to_string());
                Ok(Some((out, recv_ty)))
            }
            "filter" => {
                let closure = match closure {
                    Some(c) => c,
                    None => return Ok(None),
                };
                let out = self.tmp("filtered");
                self.pre(0, format!("{out} := {recv}"));
                self.pre(0, format!("if {out} != nil {{"));
                self.scopes.push(HashMap::new());
                if let Some(p) = closure.inputs.first() {
                    let name = go_keyword_escape(&pat_ident_raw(p)?);
                    if idents_in_expr(&closure.body).contains(&name) {
                        let rhs = if is_ptr {
                            format!("*{out}")
                        } else {
                            out.clone()
                        };
                        self.pre(1, format!("{name} := {rhs}"));
                    }
                    self.bind(&name, inner_ty.clone());
                }
                let (cond, _) = self.expr_nested(&closure.body, Some(&GoType::Bool), 1)?;
                self.pre(1, format!("if !({cond}) {{"));
                self.pre(2, format!("{out} = nil"));
                self.pre(1, "}".to_string());
                self.pre(0, "}".to_string());
                self.scopes.pop();
                Ok(Some((out, recv_ty)))
            }
            "unwrap_or_else" | "unwrap_or" => {
                let out = self.tmp("val");
                self.pre(0, format!("var {out} {}", inner_ty.render()));
                self.pre(0, format!("if {recv} != nil {{"));
                let rhs = if is_ptr {
                    format!("*({recv})")
                } else {
                    recv.clone()
                };
                self.pre(1, format!("{out} = {rhs}"));
                self.pre(0, "} else {".to_string());
                let default_expr = match (closure, mc.args.first()) {
                    (Some(c), _) => &*c.body,
                    (None, Some(e)) => e,
                    _ => return Ok(None),
                };
                let (body, _) = self.expr_nested(default_expr, Some(&inner_ty), 1)?;
                self.pre(1, format!("{out} = {body}"));
                self.pre(0, "}".to_string());
                Ok(Some((out, inner_ty)))
            }
            _ => Ok(None),
        }
    }

    pub(crate) fn nil_match(
        &mut self,
        m: &syn::ExprMatch,
        scrut: &str,
        sty: &GoType,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let (some_arm, none_arm) = split_option_arms(&m.arms, m.span())?;
        let bind = go_keyword_escape(&some_bind_ident(some_arm)?);
        let held = self.tmp("opt");
        self.push(indent, &format!("if {held} := {scrut}; {held} != nil {{"));
        self.scopes.push(HashMap::new());
        match sty {
            GoType::Pointer(inner) => {
                self.push(indent + 1, &format!("{bind} := *{held}"));
                self.bind(&bind, (**inner).clone());
            }
            other => {
                self.push(indent + 1, &format!("{bind} := {held}"));
                self.bind(&bind, other.clone());
            }
        }
        self.arm_body(&some_arm.body, indent + 1, sink)?;
        self.scopes.pop();
        self.push(indent, "} else {");
        self.arm_body(&none_arm.body, indent + 1, sink)?;
        self.push(indent, "}");
        Ok(())
    }

    pub(crate) fn let_match(
        &mut self,
        name: &str,
        m: &syn::ExprMatch,
        indent: usize,
    ) -> Result<()> {
        let ty = self.probe_match_type(m)?;
        self.push(indent, &format!("var {name} {}", ty.render()));
        let saved = self.assign_types.insert(name.to_string(), ty.clone());
        self.emit_match(m, indent, &Sink::Assign(name.to_string()))?;
        match saved {
            Some(prev) => self.assign_types.insert(name.to_string(), prev),
            None => self.assign_types.remove(name),
        };
        self.bind(name, ty);
        Ok(())
    }

    pub(crate) fn probe_match_type(&mut self, m: &syn::ExprMatch) -> Result<GoType> {
        if self.probe_depth > 4 {
            return unsupported("match probe too deep", m.span());
        }
        self.probe_depth += 1;
        let result = self.probe_match_type_inner(m);
        self.probe_depth -= 1;
        result
    }

    fn probe_match_type_inner(&mut self, m: &syn::ExprMatch) -> Result<GoType> {
        let sty = self.probe_type(&m.expr, None)?;
        let base = match &sty {
            GoType::Pointer(t) => (**t).clone(),
            other => other.clone(),
        };
        let variant_binding = |em: &mut Self, arm: &syn::Arm| {
            if let syn::Pat::TupleStruct(ts) = &arm.pat {
                let segs: Vec<String> = ts
                    .path
                    .segments
                    .iter()
                    .map(|x| x.ident.to_string())
                    .collect();
                if let Some((_, vdef)) = em.resolve_variant(&segs) {
                    let vdef = vdef.clone();
                    for (i, p) in ts.elems.iter().enumerate() {
                        if let syn::Pat::Ident(pi) = peel_ref_pat(p)
                            && let Some(f) = vdef.fields.get(i)
                        {
                            let n = go_keyword_escape(&pi.ident.to_string());
                            em.bind(&n, f.ty.clone());
                        }
                    }
                }
            }
        };
        for arm in &m.arms {
            let (prelude_stmts, body) = match &*arm.body {
                syn::Expr::Block(b) => match b.block.stmts.split_last() {
                    Some((syn::Stmt::Expr(e, None), rest)) => (rest, e),
                    _ => continue,
                },
                other => (&[] as &[syn::Stmt], other),
            };
            if matches!(body, syn::Expr::Return(_)) {
                continue;
            }
            if matches!(body, syn::Expr::Path(p) if p.path.is_ident("None")) {
                continue;
            }
            self.scopes.push(HashMap::new());
            if let syn::Expr::Block(b) = &*arm.body {
                let _ = self.learn_vec_elems(&b.block);
                let _ = self.learn_map_types(&b.block);
            }
            if let syn::Pat::TupleStruct(ts) = &arm.pat {
                if path_last_is(&ts.path, "Some") || path_last_is(&ts.path, "Ok") {
                    if let Some(inner) = ts.elems.first()
                        && let syn::Pat::Ident(pi) = peel_ref_pat(inner)
                    {
                        let n = go_keyword_escape(&pi.ident.to_string());
                        self.bind(&n, base.clone());
                    }
                } else {
                    variant_binding(self, arm);
                }
            }
            let saved_out = std::mem::take(&mut self.out);
            let saved_prelude = std::mem::take(&mut self.prelude);
            let mut ok = true;
            for st in prelude_stmts {
                if self.stmt(st, 0, &Sink::Discard).is_err() {
                    if let syn::Stmt::Local(local) = st
                        && let syn::Pat::Ident(pi) = peel_ref_pat(&local.pat)
                        && let Some(init) = &local.init
                    {
                        let n = go_keyword_escape(&pi.ident.to_string());
                        if let Ok(t) = self.probe_type(&init.expr, None) {
                            self.bind(&n, t);
                            continue;
                        }
                    }
                    ok = false;
                    break;
                }
            }
            let probed = if ok {
                self.probe_type(body, None)
            } else {
                unsupported("arm prelude", m.span())
            };
            self.out = saved_out;
            self.prelude = saved_prelude;
            self.scopes.pop();
            if let Ok(t) = probed
                && !matches!(t, GoType::Unit)
            {
                return Ok(t);
            }
        }
        unsupported("match without a value", m.span())
    }

    pub(crate) fn let_tuple_match(
        &mut self,
        pat: &syn::PatTuple,
        m: &syn::ExprMatch,
        indent: usize,
    ) -> Result<()> {
        let targets: Vec<String> = pat
            .elems
            .iter()
            .map(|p| pat_ident_raw(p).map(|s| go_keyword_escape(&s)))
            .collect::<Result<_>>()?;
        let (recv, sep) = match self.as_split_once(&m.expr)? {
            Some(x) => x,
            None => return unsupported("tuple match scrutinee", m.expr.span()),
        };
        let (some_arm, none_arm) = split_option_arms(&m.arms, m.span())?;
        let (a_raw, b_raw) = tuple2_binds(&some_arm.pat)?;
        let (a, b) = (go_keyword_escape(&a_raw), go_keyword_escape(&b_raw));
        let some_elems = tuple_elems(&some_arm.body)?;
        let none_elems = tuple_elems(&none_arm.body)?;
        if some_elems.len() != targets.len() || none_elems.len() != targets.len() {
            return unsupported("tuple match arity", m.span());
        }
        self.scopes.push(HashMap::new());
        self.bind(&a, GoType::String);
        self.bind(&b, GoType::String);
        let mut tys = Vec::new();
        for el in &some_elems {
            tys.push(self.probe_type(el, None)?);
        }
        self.scopes.pop();
        for (t, ty) in targets.iter().zip(&tys) {
            self.push(indent, &format!("var {t} {}", ty.render()));
        }
        let ok = self.fresh("ok");
        self.push(
            indent,
            &format!("if {a}, {b}, {ok} := strings.Cut({recv}, {sep}); {ok} {{"),
        );
        self.scopes.push(HashMap::new());
        self.bind(&a, GoType::String);
        self.bind(&b, GoType::String);
        for ((t, ty), el) in targets.iter().zip(&tys).zip(&some_elems) {
            let (code, _) = self.expr(el, Some(ty))?;
            if code != "nil" {
                self.push(indent + 1, &format!("{t} = {code}"));
            }
        }
        self.scopes.pop();
        self.push(indent, "} else {");
        for ((t, ty), el) in targets.iter().zip(&tys).zip(&none_elems) {
            let (code, _) = self.expr(el, Some(ty))?;
            if code != "nil" {
                self.push(indent + 1, &format!("{t} = {code}"));
            }
        }
        self.push(indent, "}");
        for (t, ty) in targets.iter().zip(tys) {
            self.bind(t, ty);
        }
        Ok(())
    }

    pub(crate) fn tuple_match(
        &mut self,
        m: &syn::ExprMatch,
        scrutinee: &syn::ExprTuple,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let mut parts = Vec::new();
        for el in &scrutinee.elems {
            let (code, ty) = self.expr(el, None)?;
            if !ty.is_nilable() {
                return unsupported("tuple match over non-optional", el.span());
            }
            parts.push((code, ty));
        }
        let mut opened = 0;
        let mut fallback: Option<&syn::Expr> = None;
        let mut has_default = false;
        for arm in &m.arms {
            let elems: Vec<&syn::Pat> = match &arm.pat {
                syn::Pat::Tuple(pt) => pt.elems.iter().collect(),
                syn::Pat::Wild(_) => {
                    has_default = true;
                    fallback = Some(&arm.body);
                    continue;
                }
                other => return unsupported("tuple match pattern", other.span()),
            };
            if elems.len() != parts.len() {
                return unsupported("tuple match arity", arm.pat.span());
            }
            let mut conds = Vec::new();
            let mut binds = Vec::new();
            for (pat, (code, ty)) in elems.iter().zip(&parts) {
                match pat {
                    syn::Pat::TupleStruct(ts) if path_last_is(&ts.path, "Some") => {
                        let inner = some_inner_pat(pat)?;
                        if matches!(peel_ref_pat(inner), syn::Pat::Wild(_)) {
                            conds.push(format!("{code} != nil"));
                            continue;
                        }
                        if let syn::Pat::Lit(pl) = peel_ref_pat(inner) {
                            let base = match ty {
                                GoType::Pointer(t) => (**t).clone(),
                                other => other.clone(),
                            };
                            let (lit, _) = self.lit_expr(&pl.lit, Some(&base))?;
                            conds.push(format!("{code} != nil && *{code} == {lit}"));
                            continue;
                        }
                        conds.push(format!("{code} != nil"));
                        let raw = pat_ident_raw(inner)?;
                        binds.push((go_keyword_escape(&raw), code.clone(), ty.clone()));
                    }
                    p if is_none_pat(p) && !matches!(p, syn::Pat::Wild(_)) => {
                        conds.push(format!("{code} == nil"));
                    }
                    syn::Pat::Wild(_) => {}
                    other => return unsupported("tuple match element", other.span()),
                }
            }
            if conds.is_empty() {
                has_default = true;
                fallback = Some(&arm.body);
                continue;
            }
            let prefix = if opened == 0 { "if" } else { "} else if" };
            self.push(indent, &format!("{prefix} {} {{", conds.join(" && ")));
            opened += 1;
            self.scopes.push(HashMap::new());
            for (name, code, ty) in binds {
                let inner = match &ty {
                    GoType::Pointer(t) => (**t).clone(),
                    other => other.clone(),
                };
                let deref = if matches!(ty, GoType::Pointer(_)) {
                    format!("*{code}")
                } else {
                    code.clone()
                };
                self.push(indent + 1, &format!("{name} := {deref}"));
                self.bind(&name, inner);
            }
            self.arm_body(&arm.body, indent + 1, sink)?;
            self.scopes.pop();
        }
        match fallback {
            Some(b) => {
                if opened == 0 {
                    self.arm_body(b, indent, sink)?;
                } else {
                    self.push(indent, "} else {");
                    self.arm_body(b, indent + 1, sink)?;
                    self.push(indent, "}");
                }
            }
            None => {
                if opened > 0 {
                    if has_default {
                        self.push(indent, "}");
                    } else {
                        self.push(indent, "} else {");
                        self.push(indent + 1, "panic(\"unreachable\")");
                        self.push(indent, "}");
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::transpile;

    #[test]
    fn when_transpile_with_nested_option_then_returns_both_levels() {
        let go =
            transpile("pub fn f(a: &str) -> Option<Option<String>> { Some(Some(a.to_string())) }")
                .unwrap()
                .code;
        assert!(go.contains("**string"), "got: {go}");
    }

    #[test]
    fn when_transpile_with_option_of_value_then_returns_pointer() {
        let go = transpile("pub fn f(a: Option<String>) -> Option<String> { a }")
            .unwrap()
            .code;
        assert!(go.contains("func F(a *string) *string {"));
    }

    #[test]
    fn when_transpile_with_unwrap_or_else_then_returns_default_in_else() {
        let go = transpile(
            "pub fn f(a: Option<String>) -> String { a.unwrap_or_else(|| String::new()) }",
        )
        .unwrap()
        .code;
        assert!(go.contains("if a != nil {"), "got: {go}");
        assert!(go.contains("} else {"), "got: {go}");
        assert!(go.contains("= \"\""), "got: {go}");
    }

    #[test]
    fn when_transpile_with_option_map_then_returns_nil_checked_block() {
        let go =
            transpile("pub fn f(a: Option<String>) -> Option<String> { a.map(|x| x.to_string()) }")
                .unwrap()
                .code;
        assert!(go.contains("if opt1 != nil {"), "got: {go}");
        assert!(!go.contains("func("), "closure must be inlined: {go}");
    }

    #[test]
    fn when_transpile_with_option_filter_then_returns_cleared_option() {
        let go = transpile(
            "pub fn f(a: Option<String>) -> Option<String> { a.filter(|x| x.len() > 3) }",
        )
        .unwrap()
        .code;
        assert!(go.contains("= nil"), "got: {go}");
    }
}
