use syn::spanned::Spanned;

use crate::contract::*;
use crate::gotype::GoType;

impl<'a> Emitter<'a> {
    pub(crate) fn error_return(&self, err: &str) -> String {
        match (&self.ret, self.returns_error) {
            (Some(GoType::Unit), true) => format!("return {err}"),
            (Some(t), true) => format!("return {}, {err}", t.zero()),
            (None, true) => format!("return {err}"),
            _ => format!("return {err}"),
        }
    }

    pub(crate) fn as_result_ctor<'e>(
        &self,
        e: &'e syn::Expr,
    ) -> Option<(bool, Option<&'e syn::Expr>)> {
        match e {
            syn::Expr::Call(c) => {
                let name = match &*c.func {
                    syn::Expr::Path(p) => last_ident(&p.path),
                    _ => return None,
                };
                match name.as_str() {
                    "Ok" => Some((true, c.args.first())),
                    "Err" => Some((false, c.args.first())),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    pub(crate) fn emit_return(&mut self, inner: &syn::Expr, indent: usize) -> Result<()> {
        if self.returns_error {
            if let syn::Expr::MethodCall(mc) = inner {
                let m = mc.method.to_string();
                if m == "ok_or" || m == "ok_or_else" {
                    let (opt, oty) = self.expr(&mc.receiver, None)?;
                    let payload = match &oty {
                        GoType::Pointer(t) => (**t).clone(),
                        other => other.clone(),
                    };
                    let err_expr = match mc.args.first() {
                        Some(syn::Expr::Closure(c)) => &*c.body,
                        Some(e) => e,
                        None => return unsupported("ok_or without argument", inner.span()),
                    };
                    let held = self.tmp("opt");
                    self.push(indent, &format!("{held} := {opt}"));
                    self.bind(&held, oty.clone());
                    self.push(indent, &format!("if {held} != nil {{"));
                    let value = if matches!(oty, GoType::Pointer(_)) {
                        format!("*{held}")
                    } else {
                        held.clone()
                    };
                    self.push(indent + 1, &format!("return {value}, nil"));
                    self.push(indent, "}");
                    let (err, _) = self.expr(err_expr, None)?;
                    let line = self.error_return(&err);
                    let _ = payload;
                    self.push(indent, &line);
                    return Ok(());
                }
            }
            if let Some((is_ok, payload)) = self.as_result_ctor(inner) {
                if is_ok {
                    if matches!(self.ret, Some(GoType::Unit)) {
                        self.push(indent, "return nil");
                        return Ok(());
                    }
                    let line = match (payload, self.ret.clone()) {
                        (Some(p), expected) => {
                            let (code, _) = self.expr(p, expected.as_ref())?;
                            format!("return {code}, nil")
                        }
                        (None, _) => "return nil".to_string(),
                    };
                    self.push(indent, &line);
                } else {
                    let err = match payload {
                        Some(p) => self.expr(p, None)?.0,
                        None => "nil".to_string(),
                    };
                    let line = self.error_return(&err);
                    self.push(indent, &line);
                }
                return Ok(());
            }
        }
        if self.returns_error {
            if let syn::Expr::Call(c) = peel_parens(inner) {
                if let syn::Expr::Path(p) = &*c.func {
                    if let Some(sig) = self.sig_of_path(&p.path) {
                        if sig.returns_error {
                            let mut args = Vec::new();
                            for (i, a) in c.args.iter().enumerate() {
                                let (code, _) = self.expr(a, sig.params.get(i))?;
                                args.push(code);
                            }
                            self.push(
                                indent,
                                &format!("return {}({})", sig.go_name, args.join(", ")),
                            );
                            return Ok(());
                        }
                    }
                }
            }
        }
        let expected = self.ret.clone();
        let (code, _) = self.expr(inner, expected.as_ref())?;
        let line = if self.returns_error {
            format!("return {code}, nil")
        } else {
            format!("return {code}")
        };
        self.push(indent, &line);
        Ok(())
    }

    pub(crate) fn try_expr(&mut self, inner: &syn::Expr) -> Result<(String, GoType)> {
        if let syn::Expr::MethodCall(mc) = inner {
            let m = mc.method.to_string();
            if m == "ok_or_else" || m == "ok_or" {
                let (recv, rty) = self.expr(&mc.receiver, None)?;
                let payload = match &rty {
                    GoType::Pointer(t) => (**t).clone(),
                    GoType::Interface(_) => rty.clone(),
                    _ => return unsupported("ok_or_else receiver", inner.span()),
                };
                let err_expr = match mc.args.first() {
                    Some(syn::Expr::Closure(c)) => &*c.body,
                    Some(e) => e,
                    None => return unsupported("ok_or_else argument", inner.span()),
                };
                let opt = self.tmp("opt");
                self.pre(0, format!("{opt} := {recv}"));
                self.pre(0, format!("if {opt} == nil {{"));
                let (err, _) = self.expr_nested(err_expr, None, 1)?;
                let ret = self.error_return(&err);
                self.pre(1, ret);
                self.pre(0, "}".to_string());
                let value = if matches!(rty, GoType::Pointer(_)) {
                    format!("*{opt}")
                } else {
                    opt
                };
                return Ok((value, payload));
            }
        }
        if let syn::Expr::Call(c) = inner {
            if let syn::Expr::Path(p) = &*c.func {
                if let Some(sig) = self.sig_of_path(&p.path) {
                    if sig.returns_error {
                        let mut args = Vec::new();
                        for (i, a) in c.args.iter().enumerate() {
                            let (code, _) = self.expr(a, sig.params.get(i))?;
                            args.push(code);
                        }
                        let err = self.tmp("err");
                        let payload = match sig.ret {
                            Some(GoType::Unit) | None => {
                                self.pre(
                                    0,
                                    format!("{err} := {}({})", sig.go_name, args.join(", ")),
                                );
                                self.pre(0, format!("if {err} != nil {{"));
                                let ret = self.error_return(&err);
                                self.pre(1, ret);
                                self.pre(0, "}".to_string());
                                return Ok((String::new(), GoType::Unit));
                            }
                            Some(t) => t,
                        };
                        let val = self.tmp("v");
                        self.pre(
                            0,
                            format!("{val}, {err} := {}({})", sig.go_name, args.join(", ")),
                        );
                        self.pre(0, format!("if {err} != nil {{"));
                        let ret = self.error_return(&err);
                        self.pre(1, ret);
                        self.pre(0, "}".to_string());
                        return Ok((val, payload));
                    }
                }
            }
        }
        let (code, ty) = self.expr(inner, None)?;
        match ty {
            GoType::Pointer(elem) => {
                let opt = self.tmp("opt");
                self.pre(0, format!("{opt} := {code}"));
                self.pre(0, format!("if {opt} == nil {{"));
                let ret = if self.returns_error {
                    self.error_return("nil")
                } else {
                    "return nil".to_string()
                };
                self.pre(1, ret);
                self.pre(0, "}".to_string());
                Ok((format!("*{opt}"), *elem))
            }
            GoType::Interface(n) => {
                let opt = self.tmp("opt");
                self.pre(0, format!("{opt} := {code}"));
                self.pre(0, format!("if {opt} == nil {{"));
                self.pre(1, "return nil".to_string());
                self.pre(0, "}".to_string());
                Ok((opt, GoType::Interface(n)))
            }
            GoType::Int => {
                let idx = self.tmp("idx");
                self.pre(0, format!("{idx} := {code}"));
                self.pre(0, format!("if {idx} == -1 {{"));
                let ret = if self.returns_error {
                    self.error_return("nil")
                } else {
                    "return nil".to_string()
                };
                self.pre(1, ret);
                self.pre(0, "}".to_string());
                Ok((idx, GoType::Int))
            }
            _ => unsupported("? operator operand", inner.span()),
        }
    }

    pub(crate) fn try_result_predicate(
        &mut self,
        recv: &syn::Expr,
        method: &str,
    ) -> Result<Option<(String, GoType)>> {
        let syn::Expr::Call(c) = recv else {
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
        let err = self.tmp("err");
        self.pre(
            0,
            format!("_, {err} := {}({})", sig.go_name, args.join(", ")),
        );
        let cmp = if method == "is_err" { "!=" } else { "==" };
        Ok(Some((format!("{err} {cmp} nil"), GoType::Bool)))
    }

    pub(crate) fn try_unwrap_result(
        &mut self,
        recv: &syn::Expr,
    ) -> Result<Option<(String, GoType)>> {
        let syn::Expr::Call(c) = recv else {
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
        let payload = match sig.ret {
            Some(t) => t,
            None => return unsupported("unwrap on unit Result", recv.span()),
        };
        let val = self.tmp("v");
        let err = self.tmp("err");
        self.pre(
            0,
            format!("{val}, {err} := {}({})", sig.go_name, args.join(", ")),
        );
        self.pre(0, format!("if {err} != nil {{"));
        self.pre(1, format!("t.Fatalf(\"unexpected error: %v\", {err})"));
        self.pre(0, "}".to_string());
        Ok(Some((val, payload)))
    }
}

#[cfg(test)]
mod tests {
    use crate::transpile;

    fn code(src: &str) -> String {
        transpile(src).unwrap().code
    }

    #[test]
    fn result_return_gains_a_trailing_error() {
        let go = code("pub fn f(a: &str) -> Result<String, String> { Ok(a.to_string()) }");
        assert!(
            go.contains("func F(a string) (string, error) {"),
            "got: {go}"
        );
        assert!(go.contains("return a, nil"), "got: {go}");
    }

    #[test]
    fn err_returns_the_zero_value_alongside_the_error() {
        let go = code(
            "pub fn f(a: &str) -> Result<String, String> { if a.is_empty() { return Err(err!(\"empty\")); } Ok(a.to_string()) }",
        );
        assert!(
            go.contains("return \"\", fmt.Errorf(\"empty\")"),
            "got: {go}"
        );
    }

    #[test]
    fn question_mark_propagates_the_error() {
        let go = code(
            "pub fn g(a: &str) -> Result<String, String> { Ok(a.to_string()) }\npub fn f(a: &str) -> Result<String, String> { let v = g(a)?; Ok(v) }",
        );
        assert!(go.contains("if err"), "got: {go}");
        assert!(go.contains("return \"\", err"), "got: {go}");
    }
}
