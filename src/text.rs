use std::collections::HashMap;

use proc_macro2::Span;
use syn::Token;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;

use crate::TranspileError;
use crate::contract::*;
use crate::gotype::GoType;
use crate::options::*;

pub(crate) fn convert_format(s: &str, span: Span) -> Result<(String, usize, Vec<String>)> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut count = 0;
    let mut captured = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '{' if chars.get(i + 1) == Some(&'{') => {
                out.push('{');
                i += 2;
            }
            '{' => {
                let end = match chars[i..].iter().position(|&c| c == '}') {
                    Some(off) => i + off,
                    None => return unsupported("unclosed { in format string", span),
                };
                let spec: String = chars[i + 1..end].iter().collect();
                match spec.as_str() {
                    "" | ":?" => {
                        out.push_str("%v");
                        count += 1;
                    }
                    s if s.starts_with(':')
                        && s.len() > 1
                        && s[1..]
                            .chars()
                            .all(|c| c.is_ascii_digit() || c == 'x' || c == 'X')
                        && s.ends_with(['x', 'X']) =>
                    {
                        out.push_str(&format!("%{}", &s[1..]));
                        count += 1;
                    }
                    other if is_simple_ident(other) => {
                        out.push_str("%v");
                        captured.push(other.to_string());
                    }
                    other => {
                        return unsupported(&format!("format spec {{{other}}}"), span);
                    }
                }
                i = end + 1;
            }
            '}' if chars.get(i + 1) == Some(&'}') => {
                out.push('}');
                i += 2;
            }
            '}' => return unsupported("stray } in format string", span),
            '%' => {
                out.push_str("%%");
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Ok((out, count, captured))
}

pub(crate) fn as_components_next_back(e: &syn::Expr) -> Option<&syn::Expr> {
    if let syn::Expr::MethodCall(outer) = e
        && outer.method == "next_back"
        && outer.args.is_empty()
        && let syn::Expr::MethodCall(inner) = &*outer.receiver
        && inner.method == "components"
        && inner.args.is_empty()
    {
        return Some(&inner.receiver);
    }
    None
}

impl<'a> Emitter<'a> {
    pub(crate) fn as_split_once(&mut self, e: &syn::Expr) -> Result<Option<(String, String)>> {
        if let syn::Expr::MethodCall(mc) = e
            && mc.method == "split_once"
        {
            let (r, rty) = self.expr(&mc.receiver, None)?;
            if rty != GoType::String {
                return unsupported("split_once on non-string", e.span());
            }
            let arg = match mc.args.first() {
                Some(a) => a,
                None => return unsupported("split_once without argument", e.span()),
            };
            let (sep, _) = self.expr(arg, Some(&GoType::String))?;
            return Ok(Some((r, sep)));
        }
        Ok(None)
    }

    pub(crate) fn cut_match(
        &mut self,
        m: &syn::ExprMatch,
        recv: &str,
        sep: &str,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let (some_arm, none_arm) = split_option_arms(&m.arms, m.span())?;
        let (a_raw, b_raw) = tuple2_binds(&some_arm.pat)?;
        let (a, b) = (go_keyword_escape(&a_raw), go_keyword_escape(&b_raw));
        let ok = self.fresh("ok");
        self.push(
            indent,
            &format!("{a}, {b}, {ok} := strings.Cut({recv}, {sep})"),
        );
        self.bind(&a, GoType::String);
        self.bind(&b, GoType::String);
        self.bind(&ok, GoType::Bool);
        self.push(indent, &format!("if {ok} {{"));
        self.scopes.push(HashMap::new());
        self.arm_body(&some_arm.body, indent + 1, sink)?;
        self.scopes.pop();
        self.push(indent, "} else {");
        self.arm_body(&none_arm.body, indent + 1, sink)?;
        self.push(indent, "}");
        Ok(())
    }

    pub(crate) fn basename_match(
        &mut self,
        m: &syn::ExprMatch,
        recv_expr: &syn::Expr,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let (recv, rty) = self.expr(recv_expr, None)?;
        if rty != GoType::String {
            return unsupported("components() on non-path", recv_expr.span());
        }
        let mut normal_arm = None;
        let mut wild_arm = None;
        for arm in &m.arms {
            match &arm.pat {
                syn::Pat::TupleStruct(ts) if path_last_is(&ts.path, "Some") => {
                    if let Some(syn::Pat::TupleStruct(inner)) = ts.elems.first()
                        && path_last_is(&inner.path, "Normal")
                    {
                        let name = match inner.elems.first() {
                            Some(p) => pat_ident_raw(p)?,
                            None => {
                                return unsupported("Normal pattern binding", arm.pat.span());
                            }
                        };
                        normal_arm = Some((name, &arm.body));
                        continue;
                    }
                    return unsupported("component match pattern", arm.pat.span());
                }
                syn::Pat::Wild(_) => wild_arm = Some(&arm.body),
                other => return unsupported("component match pattern", other.span()),
            }
        }
        let ((name_raw, normal_body), wild_body) = match (normal_arm, wild_arm) {
            (Some(n), Some(w)) => (n, w),
            _ => return unsupported("component match arms", m.span()),
        };
        let name = go_keyword_escape(&name_raw);
        self.push(indent, &format!("{name} := filepath.Base({recv})"));
        self.bind(&name, GoType::String);
        self.push(indent, &format!("if {name} == \"/\" || {name} == \".\" {{"));
        self.arm_body(wild_body, indent + 1, sink)?;
        self.push(indent, "} else {");
        self.arm_body(normal_body, indent + 1, sink)?;
        self.push(indent, "}");
        Ok(())
    }

    pub(crate) fn macro_expr(
        &mut self,
        mac: &syn::Macro,
        expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        let name = last_ident(&mac.path);
        if name == "vec" {
            let elems: Punctuated<syn::Expr, Token![,]> = mac
                .parse_body_with(Punctuated::parse_terminated)
                .map_err(TranspileError::Parse)?;
            let want_elem = match expected {
                Some(GoType::Slice(t)) => Some((**t).clone()),
                _ => None,
            };
            let mut codes = Vec::new();
            let mut elem_ty = want_elem.clone();
            for e in &elems {
                let (code, t) = self.expr(e, elem_ty.as_ref())?;
                if elem_ty.is_none() {
                    elem_ty = Some(t);
                }
                codes.push(code);
            }
            let ty = GoType::Slice(Box::new(match elem_ty {
                Some(t) => t,
                None => return unsupported("empty vec! without expected type", mac.span()),
            }));
            return Ok((format!("{}{{{}}}", ty.render(), codes.join(", ")), ty));
        }
        if name != "format" && name != "err" && name != "write" {
            return unsupported(&format!("macro {name}!"), mac.span());
        }
        let args: Punctuated<syn::Expr, Token![,]> = mac
            .parse_body_with(Punctuated::parse_terminated)
            .map_err(TranspileError::Parse)?;
        let mut it = args.iter();
        if name == "write" {
            it.next();
        }
        let fmt = match it.next() {
            Some(syn::Expr::Lit(l)) => match &l.lit {
                syn::Lit::Str(s) => s.value(),
                _ => return unsupported("format! first argument", mac.span()),
            },
            _ => return unsupported("format! first argument", mac.span()),
        };
        let (go_fmt, count, captured) = convert_format(&fmt, mac.span())?;
        let mut rest = Vec::new();
        for a in it {
            rest.push(self.expr(a, None)?.0);
        }
        if rest.len() != count {
            return unsupported("format! placeholder count", mac.span());
        }
        for name in captured {
            let escaped = go_keyword_escape(&name);
            if self.lookup(&escaped).is_none() {
                return unsupported(&format!("unknown identifier {name} in format"), mac.span());
            }
            rest.push(escaped);
        }
        let quoted = format!("\"{}\"", escape_go_str(&go_fmt));
        let go_fn = if name == "err" {
            "fmt.Errorf"
        } else {
            "fmt.Sprintf"
        };
        let code = if rest.is_empty() {
            format!("{go_fn}({quoted})")
        } else {
            format!("{go_fn}({quoted}, {})", rest.join(", "))
        };
        Ok((code, GoType::String))
    }
}

#[cfg(test)]
mod tests {
    use crate::{TranspileError, transpile};

    #[test]
    fn when_transpile_with_format_placeholders_then_returns_go_verbs() {
        let go = transpile("pub fn f(a: &str) -> String { format!(\"x={} y={}\", a, a) }")
            .unwrap()
            .code;
        assert!(go.contains("fmt.Sprintf(\"x=%v y=%v\", a, a)"), "got: {go}");
    }

    #[test]
    fn when_transpile_with_escaped_braces_then_returns_literal_braces() {
        let go = transpile("pub fn f(a: &str) -> String { format!(\"${{{}}}\", a) }")
            .unwrap()
            .code;
        assert!(go.contains("\"${%v}\""), "got: {go}");
    }

    #[test]
    fn when_transpile_with_inline_capture_then_returns_argument() {
        let go = transpile("pub fn f(name: &str) -> String { format!(\"hi {name}\") }")
            .unwrap()
            .code;
        assert!(go.contains("fmt.Sprintf(\"hi %v\", name)"), "got: {go}");
    }

    #[test]
    fn when_transpile_with_width_spec_then_returns_unsupported() {
        let err = transpile("pub fn f(a: &str) -> String { format!(\"{:>8}\", a) }").unwrap_err();
        assert!(matches!(err, TranspileError::Unsupported { .. }));
    }

    #[test]
    fn when_transpile_with_find_then_returns_optional_index() {
        let go = transpile("pub fn f(a: &str) -> Option<usize> { a.find(':') }")
            .unwrap()
            .code;
        assert!(go.contains("strFind("), "got: {go}");
        assert!(go.contains("*int"), "got: {go}");
    }
}
