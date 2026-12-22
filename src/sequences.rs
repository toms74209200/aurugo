use std::collections::HashMap;

use syn::spanned::Spanned;

use crate::contract::*;
use crate::gotype::GoType;

impl<'a> Emitter<'a> {
    pub(crate) fn peel_iter<'e>(&self, e: &'e syn::Expr) -> (&'e syn::Expr, bool) {
        let mut cur = e;
        let mut reversed = false;
        loop {
            match cur {
                syn::Expr::MethodCall(mc)
                    if matches!(
                        mc.method.to_string().as_str(),
                        "iter" | "into_iter" | "iter_mut" | "collect" | "cloned" | "copied"
                    ) && mc.args.is_empty() =>
                {
                    cur = &mc.receiver;
                }
                syn::Expr::MethodCall(mc) if mc.method == "rev" && mc.args.is_empty() => {
                    reversed = !reversed;
                    cur = &mc.receiver;
                }
                syn::Expr::Reference(r) => cur = &r.expr,
                syn::Expr::Paren(p) => cur = &p.expr,
                _ => return (cur, reversed),
            }
        }
    }

    pub(crate) fn try_iter_combinator(
        &mut self,
        mc: &syn::ExprMethodCall,
        method: &str,
    ) -> Result<Option<(String, GoType)>> {
        if !matches!(
            method,
            "position" | "any" | "all" | "map" | "filter_map" | "find"
        ) {
            return Ok(None);
        }
        let (seq_expr, reversed) = self.peel_iter(&mc.receiver);
        let elem_ty = match self.probe_type(seq_expr, None)? {
            GoType::Slice(t) => *t,
            _ => return Ok(None),
        };
        let closure = match mc.args.first() {
            Some(syn::Expr::Closure(c)) => c,
            _ => return Ok(None),
        };
        let (seq, _) = self.expr(seq_expr, None)?;

        self.scopes.push(HashMap::new());
        let raw_pat = match closure.inputs.first() {
            Some(p) => p,
            None => return Ok(None),
        };
        let tuple_pat = matches!(peel_ref_pat(raw_pat), syn::Pat::Tuple(_));
        let param = if tuple_pat {
            self.tmp("it")
        } else {
            go_keyword_escape(&pat_ident_raw(peel_ref_pat(raw_pat))?)
        };
        self.bind(&param, elem_ty.clone());
        let uses_param = tuple_pat || idents_in_expr(&closure.body).contains(&param);
        let loop_var = if uses_param { param.as_str() } else { "_" };
        let mut destructure: Vec<String> = Vec::new();
        if tuple_pat {
            if let (syn::Pat::Tuple(pt), GoType::Tuple(elems)) = (peel_ref_pat(raw_pat), &elem_ty) {
                if pt.elems.len() != elems.len() {
                    return unsupported("closure tuple arity", raw_pat.span());
                }
                for (i, p) in pt.elems.iter().enumerate() {
                    if matches!(p, syn::Pat::Wild(_)) {
                        continue;
                    }
                    let name = go_keyword_escape(&pat_ident_raw(p)?);
                    destructure.push(format!("{name} := {param}.F{i}"));
                    self.bind(&name, elems[i].clone());
                }
            }
        }
        let idx = self.tmp("i");

        let result = match method {
            "position" => {
                let out = self.tmp("pos");
                let idx = self.tmp("i");
                self.pre(0, format!("var {out} *int"));
                self.open_loop(&idx, loop_var, &seq, reversed, true, &destructure);
                let (cond, _) = self.expr_nested(&closure.body, Some(&GoType::Bool), 1)?;
                self.pre(1, format!("if {cond} {{"));
                let hold = self.tmp("idx");
                self.pre(2, format!("{hold} := {idx}"));
                self.pre(2, format!("{out} = &{hold}"));
                self.pre(2, "break".to_string());
                self.pre(1, "}".to_string());
                self.pre(0, "}".to_string());
                (out, GoType::Pointer(Box::new(GoType::Int)))
            }
            "any" | "all" => {
                let out = self.tmp(method);
                let init = if method == "any" { "false" } else { "true" };
                let hit = if method == "any" { "true" } else { "false" };
                self.pre(0, format!("{out} := {init}"));
                self.open_loop(&idx, loop_var, &seq, reversed, false, &destructure);
                let (cond, _) = self.expr_nested(&closure.body, Some(&GoType::Bool), 1)?;
                let test = if method == "any" {
                    cond
                } else {
                    format!("!({cond})")
                };
                self.pre(1, format!("if {test} {{"));
                self.pre(2, format!("{out} = {hit}"));
                self.pre(2, "break".to_string());
                self.pre(1, "}".to_string());
                self.pre(0, "}".to_string());
                (out, GoType::Bool)
            }
            "map" | "filter_map" => {
                let body_ty = self.probe_type(&closure.body, None)?;
                let out_elem = if method == "filter_map" {
                    match &body_ty {
                        GoType::Pointer(t) => (**t).clone(),
                        _ => return Ok(None),
                    }
                } else {
                    body_ty.clone()
                };
                let out = self.tmp("mapped");
                self.pre(
                    0,
                    format!("{out} := make([]{}, 0, len({seq}))", out_elem.render()),
                );
                self.open_loop(&idx, loop_var, &seq, reversed, false, &destructure);
                let (body, _) = self.expr_nested(&closure.body, None, 1)?;
                if method == "filter_map" {
                    let item = self.tmp("item");
                    self.pre(1, format!("{item} := {body}"));
                    self.pre(1, format!("if {item} != nil {{"));
                    self.pre(2, format!("{out} = append({out}, *{item})"));
                    self.pre(1, "}".to_string());
                } else {
                    self.pre(1, format!("{out} = append({out}, {body})"));
                }
                self.pre(0, "}".to_string());
                (out, GoType::Slice(Box::new(out_elem)))
            }
            "find" => {
                let out = self.tmp("found");
                self.pre(0, format!("var {out} *{}", elem_ty.render()));
                self.open_loop(&idx, loop_var, &seq, reversed, false, &destructure);
                let (cond, _) = self.expr_nested(&closure.body, Some(&GoType::Bool), 1)?;
                self.pre(1, format!("if {cond} {{"));
                let hold = self.tmp("hit");
                self.pre(2, format!("{hold} := {loop_var}"));
                self.pre(2, format!("{out} = &{hold}"));
                self.pre(2, "break".to_string());
                self.pre(1, "}".to_string());
                self.pre(0, "}".to_string());
                (out, GoType::Pointer(Box::new(elem_ty.clone())))
            }
            _ => return Ok(None),
        };
        self.scopes.pop();
        Ok(Some(result))
    }

    fn open_loop(
        &mut self,
        idx: &str,
        var: &str,
        seq: &str,
        reversed: bool,
        needs_index: bool,
        destructure: &[String],
    ) {
        if reversed {
            self.pre(
                0,
                format!("for {idx} := len({seq}) - 1; {idx} >= 0; {idx}-- {{"),
            );
            self.pre(1, format!("{var} := {seq}[{idx}]"));
        } else if needs_index {
            self.pre(0, format!("for {idx}, {var} := range {seq} {{"));
        } else {
            self.pre(0, format!("for _, {var} := range {seq} {{"));
        }
        for line in destructure {
            self.pre(1, line.clone());
        }
    }

    pub(crate) fn for_loop(&mut self, f: &syn::ExprForLoop, indent: usize) -> Result<()> {
        let (base, enumerated) = match &*f.expr {
            syn::Expr::MethodCall(mc) if mc.method == "enumerate" && mc.args.is_empty() => {
                (&*mc.receiver, true)
            }
            other => (other, false),
        };
        if let syn::Expr::Range(r) = base {
            let lo = match &r.start {
                Some(e) => self.expr(e, Some(&GoType::Int))?.0,
                None => return unsupported("range without a start", f.expr.span()),
            };
            let hi = match &r.end {
                Some(e) => self.expr(e, Some(&GoType::Int))?.0,
                None => return unsupported("range without an end", f.expr.span()),
            };
            let cmp = if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                "<="
            } else {
                "<"
            };
            let pat = peel_ref_pat(&f.pat);
            let var = match pat {
                syn::Pat::Wild(_) => self.tmp("i"),
                other => go_keyword_escape(&pat_ident_raw(other)?),
            };
            self.scopes.push(HashMap::new());
            self.bind(&var, GoType::Int);
            self.push(
                indent,
                &format!("for {var} := {lo}; {var} {cmp} {hi}; {var}++ {{"),
            );
            self.block(&f.body, indent + 1, &Sink::Discard)?;
            self.scopes.pop();
            self.push(indent, "}");
            return Ok(());
        }
        let (iter_expr, reversed) = self.peel_iter(base);
        let (iter, ity) = self.expr(iter_expr, None)?;
        let elem = match ity {
            GoType::Slice(t) => *t,
            _ => return unsupported("for over non-slice", f.expr.span()),
        };
        let mut pat = peel_ref_pat(&f.pat);
        let mut index_name = String::from("_");
        if enumerated {
            let syn::Pat::Tuple(pt) = pat else {
                return unsupported("enumerate without a tuple pattern", f.pat.span());
            };
            if pt.elems.len() != 2 {
                return unsupported("enumerate pattern arity", f.pat.span());
            }
            if !matches!(&pt.elems[0], syn::Pat::Wild(_)) {
                index_name = go_keyword_escape(&pat_ident_raw(&pt.elems[0])?);
            }
            pat = peel_ref_pat(&pt.elems[1]);
        }
        let tuple_pat = matches!(pat, syn::Pat::Tuple(_));
        let var = if tuple_pat {
            self.tmp("it")
        } else {
            go_keyword_escape(&pat_ident_raw(pat)?)
        };
        self.scopes.push(HashMap::new());
        self.bind(&var, elem.clone());
        if index_name != "_" {
            self.bind(&index_name, GoType::Int);
        }
        if reversed {
            let idx = if index_name == "_" {
                self.tmp("i")
            } else {
                index_name.clone()
            };
            self.push(
                indent,
                &format!("for {idx} := len({iter}) - 1; {idx} >= 0; {idx}-- {{"),
            );
            self.push(indent + 1, &format!("{var} := {iter}[{idx}]"));
        } else {
            self.push(
                indent,
                &format!("for {index_name}, {var} := range {iter} {{"),
            );
        }
        if tuple_pat {
            if let (syn::Pat::Tuple(pt), GoType::Tuple(elems)) = (pat, &elem) {
                if pt.elems.len() != elems.len() {
                    return unsupported("for tuple arity", f.pat.span());
                }
                for (i, p) in pt.elems.iter().enumerate() {
                    if matches!(p, syn::Pat::Wild(_)) {
                        continue;
                    }
                    let name = go_keyword_escape(&pat_ident_raw(p)?);
                    self.push(indent + 1, &format!("{name} := {var}.F{i}"));
                    self.bind(&name, elems[i].clone());
                }
            }
        }
        self.block(&f.body, indent + 1, &Sink::Discard)?;
        self.scopes.pop();
        self.push(indent, "}");
        Ok(())
    }

    pub(crate) fn index_expr(&mut self, ix: &syn::ExprIndex) -> Result<(String, GoType)> {
        let (base, bty) = self.expr(&ix.expr, None)?;
        match &*ix.index {
            syn::Expr::Range(r) => {
                if bty != GoType::String {
                    return unsupported("slicing non-string", ix.span());
                }
                if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                    return unsupported("inclusive range", ix.span());
                }
                let lo = match &r.start {
                    Some(e) => self.expr(e, Some(&GoType::Int))?.0.replace(' ', ""),
                    None => String::new(),
                };
                let hi = match &r.end {
                    Some(e) => self.expr(e, Some(&GoType::Int))?.0.replace(' ', ""),
                    None => String::new(),
                };
                Ok((format!("{base}[{lo}:{hi}]"), GoType::String))
            }
            idx => {
                let elem = match &bty {
                    GoType::Slice(t) => (**t).clone(),
                    GoType::Map(k, v) => {
                        let (key, _) = self.expr(idx, Some(k))?;
                        return Ok((format!("{base}[{key}]"), (**v).clone()));
                    }
                    _ => return unsupported("indexing this type", ix.span()),
                };
                let (i, _) = self.expr(idx, Some(&GoType::Int))?;
                Ok((format!("{base}[{i}]"), elem))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::transpile;

    fn code(src: &str) -> String {
        transpile(src).unwrap().code
    }

    #[test]
    fn position_becomes_a_loop_yielding_an_optional_index() {
        let go =
            code("pub fn f(a: &[String]) -> Option<usize> { a.iter().position(|x| x == \"y\") }");
        assert!(go.contains("func F(a []string) *int {"), "got: {go}");
        assert!(go.contains("for "), "got: {go}");
        assert!(go.contains("break"), "got: {go}");
    }

    #[test]
    fn any_short_circuits() {
        let go = code("pub fn f(a: &[String]) -> bool { a.iter().any(|x| x == \"y\") }");
        assert!(go.contains("break"), "got: {go}");
        assert!(!go.contains("func("), "closure must be inlined: {go}");
    }

    #[test]
    fn map_collect_builds_a_slice() {
        let go = code(
            "pub fn f(a: &[String]) -> Vec<String> { a.iter().map(|x| x.to_uppercase()).collect() }",
        );
        assert!(go.contains("append("), "got: {go}");
    }
}
