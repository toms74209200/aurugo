use std::collections::HashMap;

use proc_macro2::Span;
use syn::Token;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;

use crate::TranspileError;
use crate::contract::*;
use crate::gotype::{GoType, is_result, map_type};
use crate::sums::MatchesArgs;
use crate::tests::*;
use crate::text::*;

pub(crate) fn bin_op_str(op: &syn::BinOp) -> Option<&'static str> {
    match op {
        syn::BinOp::Add(_) => Some("+"),
        syn::BinOp::Sub(_) => Some("-"),
        syn::BinOp::Mul(_) => Some("*"),
        syn::BinOp::BitXor(_) => Some("^"),
        syn::BinOp::Eq(_) => Some("=="),
        syn::BinOp::Ne(_) => Some("!="),
        syn::BinOp::Lt(_) => Some("<"),
        syn::BinOp::Le(_) => Some("<="),
        syn::BinOp::Gt(_) => Some(">"),
        syn::BinOp::Ge(_) => Some(">="),
        syn::BinOp::And(_) => Some("&&"),
        syn::BinOp::Or(_) => Some("||"),
        syn::BinOp::Div(_) => Some("/"),
        syn::BinOp::Rem(_) => Some("%"),
        syn::BinOp::BitAnd(_) => Some("&"),
        syn::BinOp::BitOr(_) => Some("|"),
        syn::BinOp::Shl(_) => Some("<<"),
        syn::BinOp::Shr(_) => Some(">>"),
        _ => None,
    }
}

struct LocalFinder {
    name: String,
    init: Option<syn::Expr>,
}

impl<'ast> syn::visit::Visit<'ast> for LocalFinder {
    fn visit_local(&mut self, l: &'ast syn::Local) {
        if self.init.is_none() {
            if let syn::Pat::Ident(pi) = peel_ref_pat(&l.pat) {
                if pi.ident == self.name {
                    if let Some(init) = &l.init {
                        self.init = Some((*init.expr).clone());
                    }
                }
            }
        }
        syn::visit::visit_local(self, l);
    }
}

struct InsertFinder {
    name: String,
    key: Option<syn::Expr>,
    value: Option<syn::Expr>,
}

impl<'ast> syn::visit::Visit<'ast> for InsertFinder {
    fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
        if mc.method == "insert" && self.key.is_none() && mc.args.len() == 2 {
            if let syn::Expr::Path(p) = &*mc.receiver {
                if p.path.is_ident(&self.name) {
                    self.key = mc.args.first().cloned();
                    self.value = mc.args.get(1).cloned();
                }
            }
        }
        syn::visit::visit_expr_method_call(self, mc);
    }
}

struct PushFinder {
    name: String,
    arg: Option<syn::Expr>,
    wrapped: Option<syn::Path>,
}

impl<'ast> syn::visit::Visit<'ast> for PushFinder {
    fn visit_expr_method_call(&mut self, mc: &'ast syn::ExprMethodCall) {
        if mc.method == "push" && self.arg.is_none() {
            if let syn::Expr::Path(p) = &*mc.receiver {
                if p.path.is_ident(&self.name) {
                    self.arg = mc.args.first().cloned();
                }
            }
        }
        syn::visit::visit_expr_method_call(self, mc);
    }

    fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
        if self.wrapped.is_none() && c.args.len() == 1 {
            if let (syn::Expr::Path(callee), syn::Expr::Path(arg)) = (&*c.func, &c.args[0]) {
                if arg.path.is_ident(&self.name) {
                    self.wrapped = Some(callee.path.clone());
                }
            }
        }
        syn::visit::visit_expr_call(self, c);
    }
}

pub(crate) fn idents_in_expr_block(b: &syn::Block) -> std::collections::HashSet<String> {
    let expr = syn::Expr::Block(syn::ExprBlock {
        attrs: Vec::new(),
        label: None,
        block: b.clone(),
    });
    idents_in_expr(&expr)
}

pub(crate) fn is_some_call(e: &syn::Expr) -> bool {
    matches!(e, syn::Expr::Call(c)
        if matches!(&*c.func, syn::Expr::Path(p) if last_ident(&p.path) == "Some"))
}

pub(crate) fn is_comparison(op: &str) -> bool {
    matches!(op, "==" | "!=" | "<" | "<=" | ">" | ">=" | "&&" | "||")
}

pub(crate) fn assign_op_str(op: &syn::BinOp) -> Option<&'static str> {
    match op {
        syn::BinOp::AddAssign(_) => Some("+="),
        syn::BinOp::SubAssign(_) => Some("-="),
        syn::BinOp::MulAssign(_) => Some("*="),
        syn::BinOp::BitXorAssign(_) => Some("^="),
        _ => None,
    }
}

pub(crate) fn emit_fn_code(
    ctx: &Program,
    extra_fns: &HashMap<String, FnSig>,
    sig: &syn::Signature,
    block: &syn::Block,
    self_enum: Option<&EnumDef>,
    name_override: Option<&str>,
) -> Result<String> {
    emit_fn_code_tracked(
        ctx,
        extra_fns,
        sig,
        block,
        self_enum,
        name_override,
        &mut Vec::new(),
        &[],
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn emit_fn_code_tracked(
    ctx: &Program,
    extra_fns: &HashMap<String, FnSig>,
    sig: &syn::Signature,
    block: &syn::Block,
    self_enum: Option<&EnumDef>,
    name_override: Option<&str>,
    substitutions: &mut Vec<Substitution>,
    untranslatable: &[(String, String)],
) -> Result<String> {
    if sig.asyncness.is_some() || sig.unsafety.is_some() {
        return unsupported("async/unsafe fn", sig.span());
    }
    if !sig.generics.params.is_empty() {
        return unsupported("generic fn", sig.span());
    }
    let go_name = match name_override {
        Some(n) => n.to_string(),
        None => to_go_name(&sig.ident.to_string()),
    };
    let self_target = self_enum.map(|e| e.rust_name.clone()).or_else(|| {
        name_override
            .and_then(|n| ctx.structs.iter().find(|d| n.starts_with(&d.go_name)))
            .map(|d| d.rust_name.clone())
    });
    let self_target = self_target.as_deref();
    let (ret, returns_error) = match &sig.output {
        syn::ReturnType::Default => (None, false),
        syn::ReturnType::Type(_, t) => (Some(map_type(t, self_target, &ctx.reg)?), is_result(t)),
    };
    let mut em = Emitter {
        ctx,
        extra_fns,
        self_enum,
        ret: ret.clone(),
        returns_error,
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
        untranslatable,
    };
    let mut params = Vec::new();
    if sig.receiver().is_some() {
        match self_enum {
            Some(e) => params.push(format!("v {}", e.go_name)),
            None => return unsupported("method receiver on a non-enum type", sig.span()),
        }
    }
    for input in &sig.inputs {
        if let syn::FnArg::Typed(pt) = input {
            let pname = match &*pt.pat {
                syn::Pat::Ident(pi) => go_keyword_escape(&pi.ident.to_string()),
                other => return unsupported("parameter pattern", other.span()),
            };
            let ty = map_type(&pt.ty, self_target, &ctx.reg)?;
            params.push(format!("{pname} {}", ty.render()));
            em.bind(&pname, ty);
        }
    }
    let ret_str = match (&ret, returns_error) {
        (Some(GoType::Unit), true) => " error".to_string(),
        (Some(t), true) => format!(" ({}, error)", t.render()),
        (Some(t), false) => format!(" {}", t.render()),
        (None, true) => " error".to_string(),
        (None, false) => String::new(),
    };
    let sink = if ret.is_some() {
        Sink::Tail
    } else {
        Sink::Discard
    };
    em.block(block, 1, &sink)?;
    substitutions.append(&mut em.substitutions);
    Ok(format!(
        "func {go_name}({}){ret_str} {{\n{}}}\n\n",
        params.join(", "),
        em.out
    ))
}

impl<'a> Emitter<'a> {
    pub(crate) fn block(&mut self, b: &syn::Block, indent: usize, sink: &Sink) -> Result<()> {
        self.scopes.push(HashMap::new());
        self.learn_vec_elems(b)?;
        self.learn_map_types(b)?;
        let n = b.stmts.len();
        for (i, s) in b.stmts.iter().enumerate() {
            let s_sink = if i + 1 == n {
                sink.clone()
            } else {
                Sink::Discard
            };
            self.stmt(s, indent, &s_sink)?;
        }
        self.scopes.pop();
        Ok(())
    }

    pub(crate) fn stmt(&mut self, s: &syn::Stmt, indent: usize, sink: &Sink) -> Result<()> {
        match s {
            syn::Stmt::Local(local) => self.local(local, indent),
            syn::Stmt::Expr(e, semi) => {
                let effective = if semi.is_some() {
                    Sink::Discard
                } else {
                    sink.clone()
                };
                self.expr_stmt(e, indent, &effective)
            }
            syn::Stmt::Macro(m) => self.macro_stmt(&m.mac, indent),
            syn::Stmt::Item(i) => unsupported("nested item", i.span()),
        }
    }

    pub(crate) fn expr_stmt(&mut self, e: &syn::Expr, indent: usize, sink: &Sink) -> Result<()> {
        match e {
            syn::Expr::Match(m) => self.emit_match(m, indent, sink),
            syn::Expr::ForLoop(f) => self.for_loop(f, indent),
            syn::Expr::Return(r) => {
                match &r.expr {
                    Some(inner) => self.emit_return(inner, indent)?,
                    None => self.push(indent, "return"),
                }
                Ok(())
            }
            syn::Expr::Assign(a) => {
                let (l, lty) = self.expr(&a.left, None)?;
                let (r, _) = self.expr(&a.right, Some(&lty))?;
                self.push(indent, &format!("{l} = {r}"));
                Ok(())
            }
            syn::Expr::Binary(b) if assign_op_str(&b.op).is_some() => {
                let op = assign_op_str(&b.op).unwrap();
                let (l, lty) = self.expr(&b.left, None)?;
                let (r, _) = self.expr(&b.right, Some(&lty))?;
                self.push(indent, &format!("{l} {op} {r}"));
                Ok(())
            }
            syn::Expr::MethodCall(mc) if mc.method == "push_str" || mc.method == "push" => {
                let (r, rty) = self.expr(&mc.receiver, None)?;
                let (target, rty) = match rty {
                    GoType::Pointer(inner) => (format!("*{r}"), *inner),
                    other => (r, other),
                };
                if matches!(rty, GoType::String) && mc.method == "push" {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("push without argument", e.span()),
                    };
                    let (a, aty) = self.expr(arg, Some(&GoType::Rune))?;
                    let wrapped = match aty {
                        GoType::Rune | GoType::Byte => format!("string(rune({a}))"),
                        _ => a,
                    };
                    self.push(indent, &format!("{target} += {wrapped}"));
                    return Ok(());
                }
                if let GoType::Slice(elem) = &rty {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("push without argument", e.span()),
                    };
                    let (a, _) = self.expr(arg, Some(elem))?;
                    self.push(indent, &format!("{target} = append({target}, {a})"));
                    return Ok(());
                }
                let r = target;
                if rty != GoType::String {
                    return unsupported("push_str on non-string", e.span());
                }
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("push_str without argument", e.span()),
                };
                let (a, _) = self.expr(arg, Some(&GoType::String))?;
                self.push(indent, &format!("{r} += {a}"));
                Ok(())
            }
            syn::Expr::MethodCall(mc) if mc.method == "insert" => {
                let (r, rty) = self.expr(&mc.receiver, None)?;
                let (kt, vt) = match rty {
                    GoType::Map(k, v) => (*k, *v),
                    _ => return unsupported("insert on non-map", e.span()),
                };
                let (k_arg, v_arg) = match (mc.args.first(), mc.args.get(1)) {
                    (Some(k), Some(v)) => (k, v),
                    _ => return unsupported("insert arguments", e.span()),
                };
                let (k, _) = self.expr(k_arg, Some(&kt))?;
                let (v, _) = self.expr(v_arg, Some(&vt))?;
                self.push(indent, &format!("{r}[{k}] = {v}"));
                Ok(())
            }
            syn::Expr::If(ife) => self.if_stmt(ife, indent, sink),
            syn::Expr::While(w) => {
                self.scopes.push(HashMap::new());
                if let syn::Expr::Let(el) = &*w.cond {
                    let bind = go_keyword_escape(&pat_ident_raw(some_inner_pat(&el.pat)?)?);
                    let probe = self.probe_type(&el.expr, None)?;
                    let inner = match &probe {
                        GoType::Pointer(t) => (**t).clone(),
                        other => other.clone(),
                    };
                    self.push(indent, "for {");
                    let (code, _) = self.expr(&el.expr, None)?;
                    let opt = self.tmp("opt");
                    self.push(indent + 1, &format!("{opt} := {code}"));
                    self.push(indent + 1, &format!("if {opt} == nil {{"));
                    self.push(indent + 2, "break");
                    self.push(indent + 1, "}");
                    if idents_in_expr_block(&w.body).contains(&bind) {
                        self.push(indent + 1, &format!("{bind} := *{opt}"));
                    }
                    self.bind(&bind, inner);
                    self.block(&w.body, indent + 1, &Sink::Discard)?;
                    self.push(indent, "}");
                    self.scopes.pop();
                    return Ok(());
                }
                let (cond, _) = self.expr(&w.cond, Some(&GoType::Bool))?;
                self.push(indent, &format!("for {cond} {{"));
                self.block(&w.body, indent + 1, &Sink::Discard)?;
                self.push(indent, "}");
                self.scopes.pop();
                Ok(())
            }
            syn::Expr::Loop(l) => {
                self.push(indent, "for {");
                self.block(&l.body, indent + 1, &Sink::Discard)?;
                self.push(indent, "}");
                Ok(())
            }
            syn::Expr::Break(b) if b.expr.is_none() => {
                self.push(indent, "break");
                Ok(())
            }
            syn::Expr::Continue(_) => {
                self.push(indent, "continue");
                Ok(())
            }
            syn::Expr::MethodCall(mc) if mc.method == "push" => {
                let (r, rty) = self.expr(&mc.receiver, None)?;
                let elem = match rty {
                    GoType::Slice(t) => *t,
                    _ => return unsupported("push on non-slice", e.span()),
                };
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("push without argument", e.span()),
                };
                let (a, _) = self.expr(arg, Some(&elem))?;
                self.push(indent, &format!("{r} = append({r}, {a})"));
                Ok(())
            }
            syn::Expr::Macro(m) if matches!(sink, Sink::Discard) => self.macro_stmt(&m.mac, indent),
            syn::Expr::Try(t) if matches!(sink, Sink::Discard) => {
                let (code, ty) = self.try_expr(&t.expr)?;
                if !matches!(ty, GoType::Unit) && !code.is_empty() {
                    self.push(indent, &format!("_ = {code}"));
                } else {
                    self.push(indent, "");
                    self.out.pop();
                }
                Ok(())
            }
            syn::Expr::Call(_) | syn::Expr::MethodCall(_) if matches!(sink, Sink::Discard) => {
                let (code, _) = self.expr(e, None)?;
                self.push(indent, &code);
                Ok(())
            }
            _ => match sink {
                Sink::Discard => unsupported("expression statement with unused value", e.span()),
                Sink::Tail => self.emit_return(e, indent),
                _ => {
                    let expected = self.sink_expected(sink);
                    let (code, _) = self.expr(e, expected.as_ref())?;
                    self.apply_sink(sink, &code, indent);
                    Ok(())
                }
            },
        }
    }

    pub(crate) fn local(&mut self, local: &syn::Local, indent: usize) -> Result<()> {
        let init = match &local.init {
            Some(i) => i,
            None => return unsupported("let without initializer", local.span()),
        };
        if let Some((_, diverge)) = &init.diverge {
            return self.let_else(&local.pat, &init.expr, diverge, indent);
        }
        match &local.pat {
            syn::Pat::Ident(pi) => {
                let name = go_keyword_escape(&pi.ident.to_string());
                match &*init.expr {
                    syn::Expr::Try(t) => self.let_try(&name, &t.expr, indent),
                    syn::Expr::Closure(c) => self.let_closure(&name, c, indent),
                    syn::Expr::Match(m) => self.let_match(&name, m, indent),
                    syn::Expr::Call(c)
                        if matches!(&*c.func, syn::Expr::Path(p)
                            if p.path.segments.len() == 2
                                && p.path.segments[0].ident == "HashMap"
                                && p.path.segments[1].ident == "new")
                            && self.vec_elems.contains_key(&name) =>
                    {
                        let ty = match self.vec_elems.get(&name).cloned() {
                            Some(t) => t,
                            None => {
                                return unsupported(
                                    "HashMap::new without a known type",
                                    init.expr.span(),
                                );
                            }
                        };
                        self.push(indent, &format!("{name} := {}{{}}", ty.render()));
                        self.bind(&name, ty);
                        Ok(())
                    }
                    syn::Expr::Call(c)
                        if matches!(&*c.func, syn::Expr::Path(p)
                            if p.path.segments.len() == 2
                                && p.path.segments[0].ident == "Vec"
                                && p.path.segments[1].ident == "new") =>
                    {
                        let elem = match self.infer_pushed_elem(&pi.ident.to_string()) {
                            Some(t) => t,
                            None => {
                                return unsupported(
                                    "Vec::new without a known element type",
                                    init.expr.span(),
                                );
                            }
                        };
                        let ty = GoType::Slice(Box::new(elem));
                        self.push(indent, &format!("{name} := {}{{}}", ty.render()));
                        self.bind(&name, ty);
                        Ok(())
                    }
                    syn::Expr::Call(c)
                        if matches!(&*c.func, syn::Expr::Path(p)
                            if self
                                .sig_of_path(&p.path)
                                .is_some_and(|s| s.returns_error)) =>
                    {
                        let syn::Expr::Path(p) = &*c.func else {
                            return unsupported("call target", c.span());
                        };
                        let sig = match self.sig_of_path(&p.path) {
                            Some(s) => s,
                            None => return unsupported("call target", c.span()),
                        };
                        let mut args = Vec::new();
                        for (i, a) in c.args.iter().enumerate() {
                            let (code, _) = self.expr(a, sig.params.get(i))?;
                            args.push(code);
                        }
                        let err = self.tmp("err");
                        self.push(
                            indent,
                            &format!("{name}, {err} := {}({})", sig.go_name, args.join(", ")),
                        );
                        self.push(indent, &format!("_ = {err}"));
                        if let Some(t) = &sig.ret {
                            self.bind(&name, t.clone());
                        }
                        self.result_errs.insert(name.clone(), err);
                        Ok(())
                    }
                    other => {
                        let (code, ty) = self.expr(other, None)?;
                        self.push(indent, &format!("{name} := {code}"));
                        self.bind(&name, ty);
                        Ok(())
                    }
                }
            }
            syn::Pat::Type(pt) => {
                let name = match &*pt.pat {
                    syn::Pat::Ident(pi) => go_keyword_escape(&pi.ident.to_string()),
                    other => return unsupported("annotated let pattern", other.span()),
                };
                let ty = map_type(&pt.ty, self.self_rust_name(), &self.ctx.reg)?;
                let (code, _) = self.expr(&init.expr, Some(&ty))?;
                if matches!(&*init.expr, syn::Expr::Lit(_)) {
                    self.push(indent, &format!("{name} := {}({code})", ty.render()));
                } else {
                    self.push(indent, &format!("var {name} {} = {code}", ty.render()));
                }
                self.bind(&name, ty);
                Ok(())
            }
            syn::Pat::Tuple(pt) => match &*init.expr {
                syn::Expr::Match(m) => self.let_tuple_match(pt, m, indent),
                other => {
                    let (code, ty) = self.expr(other, None)?;
                    let elems = match ty {
                        GoType::Tuple(ts) => ts,
                        _ => return unsupported("tuple let initializer", other.span()),
                    };
                    if elems.len() != pt.elems.len() {
                        return unsupported("tuple let arity", other.span());
                    }
                    let tmp = self.tmp("t");
                    self.push(indent, &format!("{tmp} := {code}"));
                    for (i, p) in pt.elems.iter().enumerate() {
                        if matches!(p, syn::Pat::Wild(_)) {
                            continue;
                        }
                        let name = go_keyword_escape(&pat_ident_raw(p)?);
                        self.push(indent, &format!("{name} := {tmp}.F{i}"));
                        self.bind(&name, elems[i].clone());
                    }
                    Ok(())
                }
            },
            other => unsupported("let pattern", other.span()),
        }
    }

    pub(crate) fn let_try(&mut self, name: &str, inner: &syn::Expr, indent: usize) -> Result<()> {
        let (code, ty) = self.try_expr(inner)?;
        self.push(indent, &format!("{name} := {code}"));
        self.bind(name, ty);
        Ok(())
    }

    pub(crate) fn let_else(
        &mut self,
        pat: &syn::Pat,
        init_expr: &syn::Expr,
        diverge: &syn::Expr,
        indent: usize,
    ) -> Result<()> {
        if matches!(pat, syn::Pat::Struct(_) | syn::Pat::TupleStruct(_))
            && !matches!(pat, syn::Pat::TupleStruct(ts) if path_last_is(&ts.path, "Some"))
        {
            return self.let_else_variant(pat, init_expr, diverge, indent);
        }
        let (a_raw, b_raw) = tuple2_binds(pat)?;
        let (a, b) = (go_keyword_escape(&a_raw), go_keyword_escape(&b_raw));
        let (recv, sep) = match self.as_split_once(init_expr)? {
            Some(x) => x,
            None => return unsupported("let-else initializer", init_expr.span()),
        };
        let ok = self.fresh("ok");
        self.push(
            indent,
            &format!("{a}, {b}, {ok} := strings.Cut({recv}, {sep})"),
        );
        self.bind(&a, GoType::String);
        self.bind(&b, GoType::String);
        self.bind(&ok, GoType::Bool);
        self.push(indent, &format!("if !{ok} {{"));
        match diverge {
            syn::Expr::Block(bl) => self.block(&bl.block, indent + 1, &Sink::Discard)?,
            other => return unsupported("let-else diverge form", other.span()),
        }
        self.push(indent, "}");
        Ok(())
    }

    pub(crate) fn emit_match(
        &mut self,
        m: &syn::ExprMatch,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        if is_path_ident(&m.expr, "self") {
            let en = match self.self_enum {
                Some(e) => e,
                None => return unsupported("match on self outside impl", m.span()),
            };
            return self.type_chain(m, "v", en, indent, sink);
        }
        if let syn::Expr::Tuple(t) = &*m.expr {
            return self.tuple_match(m, t, indent, sink);
        }
        if let Some(recv_expr) = as_components_next_back(&m.expr) {
            return self.basename_match(m, recv_expr, indent, sink);
        }
        if let Some((recv, sep)) = self.as_split_once(&m.expr)? {
            return self.cut_match(m, &recv, &sep, indent, sink);
        }
        let (scrut, sty) = self.expr(&m.expr, None)?;
        if let GoType::Interface(go_name) = &sty {
            let is_variant_match = m.arms.iter().all(|a| {
                matches!(
                    a.pat,
                    syn::Pat::Path(_)
                        | syn::Pat::TupleStruct(_)
                        | syn::Pat::Struct(_)
                        | syn::Pat::Wild(_)
                )
            });
            let en = self.ctx.enums.iter().find(|e| &e.go_name == go_name);
            if let (true, Some(en)) = (is_variant_match, en) {
                return self.type_chain(m, &scrut, en, indent, sink);
            }
        }
        match sty {
            GoType::String
            | GoType::Int
            | GoType::Byte
            | GoType::Rune
            | GoType::Uint64
            | GoType::Named(_) => self.value_chain(m, &scrut, &sty, indent, sink),
            GoType::Interface(ref go_name)
                if m.arms.iter().any(|a| {
                    matches!(&a.pat, syn::Pat::TupleStruct(ts)
                        if !path_last_is(&ts.path, "Some") && !path_last_is(&ts.path, "Ok")
                            && !path_last_is(&ts.path, "Err"))
                        || matches!(&a.pat, syn::Pat::Path(pp)
                            if !path_last_is(&pp.path, "None"))
                }) =>
            {
                let en = self
                    .ctx
                    .enums
                    .iter()
                    .find(|e| &e.go_name == go_name)
                    .cloned();
                match en {
                    Some(en) => {
                        let owned = self
                            .ctx
                            .enums
                            .iter()
                            .find(|e| e.go_name == en.go_name)
                            .expect("enum present");
                        self.type_chain(m, &scrut, owned, indent, sink)
                    }
                    None => unsupported("match scrutinee", m.expr.span()),
                }
            }
            t if t.is_nilable() => {
                let literal_arms = m.arms.iter().any(|a| {
                    matches!(&a.pat, syn::Pat::Or(_))
                        || a.guard.is_some()
                        || matches!(&a.pat, syn::Pat::TupleStruct(ts)
                        if path_last_is(&ts.path, "Some")
                            && ts.elems.first().is_some_and(|p| matches!(
                                peel_ref_pat(p),
                                syn::Pat::Lit(_) | syn::Pat::Or(_) | syn::Pat::Range(_)
                            )))
                });
                if literal_arms {
                    self.option_literal_chain(m, &scrut, &t, indent, sink)
                } else {
                    self.nil_match(m, &scrut, &t, indent, sink)
                }
            }
            _ => unsupported("match scrutinee", m.expr.span()),
        }
    }

    pub(crate) fn learn_map_types(&mut self, b: &syn::Block) -> Result<()> {
        let mut names = Vec::new();
        for stmt in &b.stmts {
            let syn::Stmt::Local(local) = stmt else {
                continue;
            };
            let syn::Pat::Ident(pi) = peel_ref_pat(&local.pat) else {
                continue;
            };
            let Some(init) = &local.init else { continue };
            let syn::Expr::Call(c) = &*init.expr else {
                continue;
            };
            let syn::Expr::Path(p) = &*c.func else {
                continue;
            };
            if p.path.segments.len() == 2
                && p.path.segments[0].ident == "HashMap"
                && p.path.segments[1].ident == "new"
            {
                names.push(pi.ident.to_string());
            }
        }
        for name in names {
            let mut finder = InsertFinder {
                name: name.clone(),
                key: None,
                value: None,
            };
            syn::visit::Visit::visit_block(&mut finder, b);
            if let (Some(k), Some(v)) = (finder.key, finder.value) {
                let kt = self.probe_type(&k, None);
                let saved_scope = self.scopes.len();
                self.scopes.push(HashMap::new());
                let mut vt = self.probe_type(&v, None);
                if vt.is_err() {
                    if let syn::Expr::Path(vp) = &v {
                        let vname = last_ident(&vp.path);
                        let mut lf = LocalFinder {
                            name: vname,
                            init: None,
                        };
                        syn::visit::Visit::visit_block(&mut lf, b);
                        if let Some(init) = lf.init {
                            let saved = std::mem::take(&mut self.out);
                            let saved_pre = std::mem::take(&mut self.prelude);
                            vt = match &init {
                                syn::Expr::Match(m) => self.probe_match_type(m),
                                other => self.probe_type(other, None),
                            };
                            self.out = saved;
                            self.prelude = saved_pre;
                        }
                    }
                }
                while self.scopes.len() > saved_scope {
                    self.scopes.pop();
                }
                if let (Ok(kt), Ok(vt)) = (kt, vt) {
                    self.vec_elems.insert(
                        go_keyword_escape(&name),
                        GoType::Map(Box::new(kt), Box::new(vt)),
                    );
                }
            }
        }
        Ok(())
    }

    pub(crate) fn learn_vec_elems(&mut self, b: &syn::Block) -> Result<()> {
        let mut names = Vec::new();
        for stmt in &b.stmts {
            let syn::Stmt::Local(local) = stmt else {
                continue;
            };
            let syn::Pat::Ident(pi) = peel_ref_pat(&local.pat) else {
                continue;
            };
            let Some(init) = &local.init else { continue };
            let syn::Expr::Call(c) = &*init.expr else {
                continue;
            };
            let syn::Expr::Path(p) = &*c.func else {
                continue;
            };
            if p.path.segments.len() == 2
                && p.path.segments[0].ident == "Vec"
                && p.path.segments[1].ident == "new"
            {
                names.push(pi.ident.to_string());
            }
        }
        for name in names {
            let mut finder = PushFinder {
                name: name.clone(),
                arg: None,
                wrapped: None,
            };
            syn::visit::Visit::visit_block(&mut finder, b);
            let mut elem = None;
            if let Some(arg) = &finder.arg {
                if let Ok(ty) = self.probe_type(arg, None) {
                    elem = Some(ty);
                }
            }
            if elem.is_none() {
                if let Some(path) = &finder.wrapped {
                    let segs: Vec<String> =
                        path.segments.iter().map(|x| x.ident.to_string()).collect();
                    if let Some((_, vdef)) = self.resolve_variant(&segs) {
                        if let Some(f) = vdef.fields.first() {
                            if let GoType::Slice(inner) = &f.ty {
                                elem = Some((**inner).clone());
                            }
                        }
                    }
                }
            }
            if let Some(ty) = elem {
                self.vec_elems.insert(go_keyword_escape(&name), ty);
            }
        }
        Ok(())
    }

    pub(crate) fn infer_pushed_elem(&mut self, name: &str) -> Option<GoType> {
        self.vec_elems.get(&go_keyword_escape(name)).cloned()
    }

    pub(crate) fn probe_if_type(&mut self, ife: &syn::ExprIf) -> Result<GoType> {
        let stmts = &ife.then_branch.stmts;
        let Some(syn::Stmt::Expr(tail, None)) = stmts.last() else {
            return unsupported("if expression without a value", ife.span());
        };
        let saved_out = std::mem::take(&mut self.out);
        let saved_prelude = std::mem::take(&mut self.prelude);
        let saved_counter = self.tmp_counter;
        self.scopes.push(HashMap::new());
        let mut result = Ok(GoType::Unit);
        for s in &stmts[..stmts.len() - 1] {
            if let Err(e) = self.stmt(s, 0, &Sink::Discard) {
                result = Err(e);
                break;
            }
        }
        if result.is_ok() {
            result = self.probe_type(tail, None);
        }
        self.scopes.pop();
        self.out = saved_out;
        self.prelude = saved_prelude;
        self.tmp_counter = saved_counter;
        result
    }

    pub(crate) fn assert_result(
        &mut self,
        actual: &syn::Expr,
        expected: &syn::Expr,
        indent: usize,
    ) -> Result<bool> {
        let ctor = match peel_parens(expected) {
            syn::Expr::Call(c) => match &*c.func {
                syn::Expr::Path(p) => {
                    let n = last_ident(&p.path);
                    if n == "Ok" || n == "Err" {
                        Some((n, c))
                    } else {
                        None
                    }
                }
                _ => None,
            },
            _ => None,
        };
        let Some((kind, call)) = ctor else {
            return Ok(false);
        };
        let (got, err, ret_ty) = match peel_parens(actual) {
            syn::Expr::Path(p) => {
                let name = go_keyword_escape(&last_ident(&p.path));
                let Some(err) = self.result_errs.get(&name).cloned() else {
                    return Ok(false);
                };
                let ty = self.lookup(&name);
                (name, err, ty)
            }
            syn::Expr::Call(ac) => {
                let syn::Expr::Path(ap) = &*ac.func else {
                    return Ok(false);
                };
                let Some(sig) = self.sig_of_path(&ap.path) else {
                    return Ok(false);
                };
                if !sig.returns_error {
                    return Ok(false);
                }
                let mut args = Vec::new();
                for (i, a) in ac.args.iter().enumerate() {
                    let (code, _) = self.expr(a, sig.params.get(i))?;
                    args.push(code);
                }
                let got = self.tmp("got");
                let err = self.tmp("err");
                self.push(
                    indent,
                    &format!("{got}, {err} := {}({})", sig.go_name, args.join(", ")),
                );
                if let Some(t) = &sig.ret {
                    self.bind(&got, t.clone());
                }
                (got, err, sig.ret.clone())
            }
            _ => return Ok(false),
        };
        if kind == "Err" {
            self.push(indent, &format!("if {err} == nil {{"));
            self.push(
                indent + 1,
                &format!("t.Errorf(\"expected an error, got %+v\", {got})"),
            );
            self.push(indent, "}");
            return Ok(true);
        }
        self.push(indent, &format!("if {err} != nil {{"));
        self.push(
            indent + 1,
            &format!("t.Fatalf(\"unexpected error: %v\", {err})"),
        );
        self.push(indent, "}");
        let want_expr = match call.args.first() {
            Some(e) => e,
            None => return unsupported("Ok without a value", expected.span()),
        };
        let (want, wty) = self.expr(want_expr, ret_ty.as_ref())?;
        let cmp = match wty {
            GoType::Interface(_)
            | GoType::Struct(_)
            | GoType::Slice(_)
            | GoType::Map(..)
            | GoType::Pointer(_)
            | GoType::Tuple(_) => format!("!reflect.DeepEqual({got}, {want})"),
            _ => format!("{got} != {want}"),
        };
        self.push(indent, &format!("if {cmp} {{"));
        self.push(
            indent + 1,
            &format!("t.Errorf(\"got %+v, want %+v\", {got}, {want})"),
        );
        self.push(indent, "}");
        Ok(true)
    }

    pub(crate) fn let_closure(
        &mut self,
        name: &str,
        c: &syn::ExprClosure,
        indent: usize,
    ) -> Result<()> {
        let mut params = Vec::new();
        let mut types = Vec::new();
        for input in &c.inputs {
            let syn::Pat::Type(pt) = input else {
                return unsupported("closure parameter without a type", input.span());
            };
            let pname = go_keyword_escape(&pat_ident_raw(peel_ref_pat(&pt.pat))?);
            let ty = map_type(&pt.ty, self.self_rust_name(), &self.ctx.reg)?;
            params.push(format!("{pname} {}", ty.render()));
            types.push((pname, ty));
        }
        self.scopes.push(HashMap::new());
        for (pname, ty) in &types {
            self.bind(pname, ty.clone());
        }
        let ret = self.probe_type(&c.body, None)?;
        let saved_out = std::mem::take(&mut self.out);
        let saved_prelude = std::mem::take(&mut self.prelude);
        let sink = Sink::Tail;
        let saved_ret = std::mem::replace(&mut self.ret, Some(ret.clone()));
        let saved_err = std::mem::replace(&mut self.returns_error, false);
        let body_result = self.expr_stmt(&c.body, 1, &sink);
        self.ret = saved_ret;
        self.returns_error = saved_err;
        let rendered = std::mem::replace(&mut self.out, saved_out);
        self.prelude = saved_prelude;
        self.scopes.pop();
        body_result?;
        self.push(
            indent,
            &format!("{name} := func({}) {} {{", params.join(", "), ret.render()),
        );
        for line in rendered.lines() {
            let depth = line.chars().take_while(|ch| *ch == '\t').count();
            self.push(indent + depth, line.trim_start_matches('\t'));
        }
        self.push(indent, "}");
        let sig = GoType::Func(types.into_iter().map(|(_, t)| t).collect(), Box::new(ret));
        self.bind(name, sig);
        Ok(())
    }

    pub(crate) fn variant_probe(
        &mut self,
        target: &str,
        pat: &syn::Pat,
        base: &GoType,
    ) -> Result<(String, Option<String>)> {
        match pat {
            syn::Pat::Lit(pl) => {
                let (lit, _) = self.lit_expr(&pl.lit, Some(base))?;
                Ok((format!("{target} == {lit}"), None))
            }
            syn::Pat::Path(pp) => {
                let segs: Vec<String> = pp
                    .path
                    .segments
                    .iter()
                    .map(|x| x.ident.to_string())
                    .collect();
                match self.resolve_variant(&segs) {
                    Some((en, vdef)) => Ok((
                        format!(
                            "func() bool {{ _, ok := {target}.({}{}); return ok }}()",
                            en.go_name, vdef.name
                        ),
                        None,
                    )),
                    None => unsupported("pattern path", pat.span()),
                }
            }
            other => unsupported("option alternative pattern", other.span()),
        }
    }

    pub(crate) fn matches_scalar(&mut self, mac: &syn::Macro) -> Result<(String, GoType)> {
        let arm: MatchesArgs = mac.parse_body().map_err(TranspileError::Parse)?;
        let (scrut, sty) = self.expr(&arm.scrutinee, None)?;
        let base = match &sty {
            GoType::Pointer(t) => (**t).clone(),
            other => other.clone(),
        };
        let held = self.tmp("mv");
        self.pre(0, format!("{held} := {scrut}"));
        self.bind(&held, sty.clone());
        let target = if matches!(sty, GoType::Pointer(_)) {
            format!("*{held}")
        } else {
            held
        };
        let mut lits = Vec::new();
        let pats: Vec<&syn::Pat> = match &arm.pat {
            syn::Pat::Or(po) => po.cases.iter().collect(),
            other => vec![other],
        };
        for p in pats {
            match peel_ref_pat(p) {
                syn::Pat::Lit(pl) => {
                    let (lit, _) = self.lit_expr(&pl.lit, Some(&base))?;
                    lits.push(format!("{target} == {lit}"));
                }
                syn::Pat::Range(r) => {
                    let lo = match &r.start {
                        Some(e) => self.expr(e, Some(&base))?.0,
                        None => return unsupported("open range pattern", mac.span()),
                    };
                    let hi = match &r.end {
                        Some(e) => self.expr(e, Some(&base))?.0,
                        None => return unsupported("open range pattern", mac.span()),
                    };
                    lits.push(format!("({target} >= {lo} && {target} <= {hi})"));
                }
                other => return unsupported("matches! pattern", other.span()),
            }
        }
        if lits.is_empty() {
            return unsupported("matches! without a literal pattern", mac.span());
        }
        Ok((format!("({})", lits.join(" || ")), GoType::Bool))
    }

    pub(crate) fn option_literal_chain(
        &mut self,
        m: &syn::ExprMatch,
        scrut: &str,
        sty: &GoType,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let base = match sty {
            GoType::Pointer(t) => (**t).clone(),
            other => other.clone(),
        };
        let held = self.tmp("ov");
        self.push(indent, &format!("{held} := {scrut}"));
        self.bind(&held, sty.clone());
        let target = format!("*{held}");
        let mut opened = 0;
        let mut fallback: Option<(&syn::Arm, Option<String>)> = None;
        for arm in &m.arms {
            let mut conds: Vec<String> = Vec::new();
            let mut binding: Option<String> = None;
            let alternatives: Vec<&syn::Pat> = match &arm.pat {
                syn::Pat::Or(po) => po.cases.iter().collect(),
                other => vec![other],
            };
            if alternatives.len() > 1 {
                let mut parts = Vec::new();
                for alt in &alternatives {
                    if is_none_pat(alt) && !matches!(alt, syn::Pat::Wild(_)) {
                        parts.push(format!("{held} == nil"));
                        continue;
                    }
                    if let syn::Pat::TupleStruct(ts) = peel_ref_pat(alt) {
                        if path_last_is(&ts.path, "Some") {
                            if let Some(inner) = ts.elems.first() {
                                let (variant_cond, _) =
                                    self.variant_probe(&target, peel_ref_pat(inner), &base)?;
                                parts.push(format!("{held} != nil && {variant_cond}"));
                                continue;
                            }
                        }
                    }
                    return unsupported("or-pattern alternative", alt.span());
                }
                let prefix = if opened == 0 { "if" } else { "} else if" };
                self.push(indent, &format!("{prefix} {} {{", parts.join(" || ")));
                opened += 1;
                self.arm_body(&arm.body, indent + 1, sink)?;
                continue;
            }
            match &arm.pat {
                p if is_none_pat(p) && !matches!(p, syn::Pat::Wild(_)) => {
                    conds.push(format!("{held} == nil"));
                }
                syn::Pat::Wild(_) => {}
                syn::Pat::Path(pp) => {
                    let segs: Vec<String> = pp
                        .path
                        .segments
                        .iter()
                        .map(|x| x.ident.to_string())
                        .collect();
                    match self.resolve_variant(&segs) {
                        Some((en, vdef)) => {
                            let tv = self.tmp("tv");
                            let ok = self.tmp("ok");
                            self.pre(
                                0,
                                format!("_, {ok} := {target}.({}{})", en.go_name, vdef.name),
                            );
                            let _ = tv;
                            conds.push(format!("{held} != nil && {ok}"));
                        }
                        None => return unsupported("option match pattern", arm.pat.span()),
                    }
                }
                syn::Pat::TupleStruct(ts) if path_last_is(&ts.path, "Some") => {
                    let inner = some_inner_pat(&arm.pat)?;
                    if let syn::Pat::Ident(pi) = peel_ref_pat(inner) {
                        let name = go_keyword_escape(&pi.ident.to_string());
                        self.aliases.insert(name.clone(), target.clone());
                        self.bind(&name, base.clone());
                        conds.push(format!("{held} != nil"));
                        if let Some((_, g)) = &arm.guard {
                            let (gc, _) = self.expr(g, Some(&GoType::Bool))?;
                            conds.push(gc);
                        }
                        self.aliases.remove(&name);
                        let prefix = if opened == 0 { "if" } else { "} else if" };
                        self.push(indent, &format!("{prefix} {} {{", conds.join(" && ")));
                        opened += 1;
                        self.scopes.push(HashMap::new());
                        if idents_in_expr(&arm.body).contains(&pi.ident.to_string()) {
                            self.push(indent + 1, &format!("{name} := {target}"));
                        }
                        self.bind(&name, base.clone());
                        self.arm_body(&arm.body, indent + 1, sink)?;
                        self.scopes.pop();
                        continue;
                    }
                    let pats: Vec<&syn::Pat> = match peel_ref_pat(inner) {
                        syn::Pat::Or(po) => po.cases.iter().collect(),
                        other => vec![other],
                    };
                    let mut lits = Vec::new();
                    for p in pats {
                        match peel_ref_pat(p) {
                            syn::Pat::Lit(pl) => {
                                let (lit, _) = self.lit_expr(&pl.lit, Some(&base))?;
                                lits.push(format!("{target} == {lit}"));
                            }
                            syn::Pat::Range(r) => {
                                let lo = match &r.start {
                                    Some(e) => self.expr(e, Some(&base))?.0,
                                    None => {
                                        return unsupported("open range pattern", arm.pat.span());
                                    }
                                };
                                let hi = match &r.end {
                                    Some(e) => self.expr(e, Some(&base))?.0,
                                    None => {
                                        return unsupported("open range pattern", arm.pat.span());
                                    }
                                };
                                lits.push(format!("({target} >= {lo} && {target} <= {hi})"));
                            }
                            syn::Pat::Wild(_) => {}
                            syn::Pat::Ident(pi) => {
                                binding = Some(go_keyword_escape(&pi.ident.to_string()));
                            }
                            other => return unsupported("option pattern", other.span()),
                        }
                    }
                    if lits.is_empty() {
                        conds.push(format!("{held} != nil"));
                    } else {
                        conds.push(format!("{held} != nil && ({})", lits.join(" || ")));
                    }
                }
                other => return unsupported("option match pattern", other.span()),
            }
            if conds.is_empty() {
                fallback = Some((arm, binding));
                continue;
            }
            let prefix = if opened == 0 { "if" } else { "} else if" };
            self.push(indent, &format!("{prefix} {} {{", conds.join(" && ")));
            opened += 1;
            self.scopes.push(HashMap::new());
            if let Some(name) = &binding {
                self.push(indent + 1, &format!("{name} := {target}"));
                self.bind(name, base.clone());
            }
            self.arm_body(&arm.body, indent + 1, sink)?;
            self.scopes.pop();
        }
        match fallback {
            Some((arm, binding)) => {
                if opened == 0 {
                    self.arm_body(&arm.body, indent, sink)?;
                } else {
                    self.push(indent, "} else {");
                    self.scopes.push(HashMap::new());
                    if let Some(name) = &binding {
                        self.push(indent + 1, &format!("{name} := {target}"));
                        self.bind(name, base.clone());
                    }
                    self.arm_body(&arm.body, indent + 1, sink)?;
                    self.scopes.pop();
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

    pub(crate) fn value_chain(
        &mut self,
        m: &syn::ExprMatch,
        scrut: &str,
        sty: &GoType,
        indent: usize,
        sink: &Sink,
    ) -> Result<()> {
        let held = self.tmp("sv");
        self.push(indent, &format!("{held} := {scrut}"));
        self.bind(&held, sty.clone());
        let mut opened = 0;
        let mut fallback: Option<(&syn::Arm, Option<String>)> = None;
        for arm in &m.arms {
            let mut conditions: Vec<String> = Vec::new();
            let mut binding: Option<String> = None;
            match &arm.pat {
                syn::Pat::Lit(pl) => {
                    let (lit, _) = self.lit_expr(&pl.lit, Some(sty))?;
                    conditions.push(format!("{held} == {lit}"));
                }
                syn::Pat::Or(po) => {
                    let mut lits = Vec::new();
                    for p in &po.cases {
                        match p {
                            syn::Pat::Lit(pl) => {
                                let (lit, _) = self.lit_expr(&pl.lit, Some(sty))?;
                                lits.push(format!("{held} == {lit}"));
                            }
                            other => return unsupported("or-pattern case", other.span()),
                        }
                    }
                    conditions.push(if lits.len() == 1 {
                        lits.join("")
                    } else {
                        format!("__OR__{}", lits.join(" || "))
                    });
                }
                syn::Pat::Wild(_) => {}
                syn::Pat::Ident(pi) => binding = Some(go_keyword_escape(&pi.ident.to_string())),
                other => return unsupported("match pattern", other.span()),
            }
            self.scopes.push(HashMap::new());
            if let Some(name) = &binding {
                self.aliases.insert(name.clone(), held.clone());
                self.bind(name, sty.clone());
            }
            if let Some((_, g)) = &arm.guard {
                let (code, _) = self.expr(g, Some(&GoType::Bool))?;
                conditions.push(code);
            }
            if conditions.is_empty() {
                self.scopes.pop();
                if let Some(name) = &binding {
                    self.aliases.remove(name);
                }
                fallback = Some((arm, binding));
                continue;
            }
            let prefix = if opened == 0 { "if" } else { "} else if" };
            let rendered = if conditions.len() == 1 {
                conditions[0].replace("__OR__", "")
            } else {
                conditions
                    .iter()
                    .map(|c| match c.strip_prefix("__OR__") {
                        Some(inner) => format!("({inner})"),
                        None => c.clone(),
                    })
                    .collect::<Vec<_>>()
                    .join(" && ")
            };
            self.push(indent, &format!("{prefix} {rendered} {{"));
            opened += 1;
            self.arm_body(&arm.body, indent + 1, sink)?;
            if let Some(name) = &binding {
                self.aliases.remove(name);
            }
            self.scopes.pop();
        }
        match fallback {
            Some((arm, binding)) => {
                if opened == 0 {
                    self.arm_body(&arm.body, indent, sink)?;
                } else {
                    self.push(indent, "} else {");
                    self.scopes.push(HashMap::new());
                    if let Some(name) = &binding {
                        self.aliases.insert(name.clone(), held.clone());
                        self.bind(name, sty.clone());
                    }
                    self.arm_body(&arm.body, indent + 1, sink)?;
                    if let Some(name) = &binding {
                        self.aliases.remove(name);
                    }
                    self.scopes.pop();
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

    pub(crate) fn arm_body(&mut self, e: &syn::Expr, indent: usize, sink: &Sink) -> Result<()> {
        match e {
            syn::Expr::Block(b) => self.block(&b.block, indent, sink),
            other => self.expr_stmt(other, indent, sink),
        }
    }

    pub(crate) fn if_stmt(&mut self, ife: &syn::ExprIf, indent: usize, sink: &Sink) -> Result<()> {
        self.scopes.push(HashMap::new());
        match &*ife.cond {
            syn::Expr::Let(el) => {
                let (scrut, sty) = self.expr(&el.expr, None)?;
                if !sty.is_nilable() {
                    return unsupported("if let scrutinee", el.expr.span());
                }
                let bind = go_keyword_escape(&pat_ident_raw(some_inner_pat(&el.pat)?)?);
                self.push(indent, &format!("if {bind} := {scrut}; {bind} != nil {{"));
                self.bind(&bind, sty);
            }
            other => {
                let (cond, cty) = self.expr(other, Some(&GoType::Bool))?;
                if cty != GoType::Bool {
                    return unsupported("if condition (expected bool)", other.span());
                }
                self.push(indent, &format!("if {cond} {{"));
            }
        }
        self.block(&ife.then_branch, indent + 1, sink)?;
        self.scopes.pop();
        match &ife.else_branch {
            Some((_, else_expr)) => {
                self.push(indent, "} else {");
                match &**else_expr {
                    syn::Expr::Block(b) => self.block(&b.block, indent + 1, sink)?,
                    nested @ syn::Expr::If(_) => self.expr_stmt(nested, indent + 1, sink)?,
                    other => return unsupported("else branch form", other.span()),
                }
                self.push(indent, "}");
            }
            None => self.push(indent, "}"),
        }
        Ok(())
    }

    pub(crate) fn macro_stmt(&mut self, mac: &syn::Macro, indent: usize) -> Result<()> {
        let name = last_ident(&mac.path);
        match name.as_str() {
            "assert_eq" => {
                let args: Punctuated<syn::Expr, Token![,]> = mac
                    .parse_body_with(Punctuated::parse_terminated)
                    .map_err(TranspileError::Parse)?;
                let mut it = args.iter();
                let (a_expr, b_expr) = match (it.next(), it.next()) {
                    (Some(a), Some(b)) => (a, b),
                    _ => return unsupported("assert_eq! arguments", mac.span()),
                };
                if self.assert_result(a_expr, b_expr, indent)? {
                    return Ok(());
                }
                let (a, aty) = self.expr(a_expr, None)?;
                let (b, _) = self.expr(b_expr, Some(&aty))?;
                let paren = |s: String| if s.contains('{') { format!("({s})") } else { s };
                let (a, b) = (paren(a), paren(b));
                if aty == GoType::Pointer(Box::new(GoType::String)) {
                    self.push(
                        indent,
                        &format!("if got, want := {a}, {b}; !eqStrPtr(got, want) {{"),
                    );
                    self.push(
                        indent + 1,
                        "t.Errorf(\"got %v, want %v\", fmtStrPtr(got), fmtStrPtr(want))",
                    );
                    self.push(indent, "}");
                    return Ok(());
                }
                if matches!(
                    aty,
                    GoType::Struct(_)
                        | GoType::Interface(_)
                        | GoType::Pointer(_)
                        | GoType::Slice(_)
                        | GoType::Map(..)
                ) {
                    self.push(
                        indent,
                        &format!("if got, want := {a}, {b}; !reflect.DeepEqual(got, want) {{"),
                    );
                    self.push(indent + 1, "t.Errorf(\"got %+v, want %+v\", got, want)");
                    self.push(indent, "}");
                    return Ok(());
                }
                self.push(indent, &format!("if got, want := {a}, {b}; got != want {{"));
                self.push(indent + 1, "t.Errorf(\"got %v, want %v\", got, want)");
                self.push(indent, "}");
                Ok(())
            }
            "assert" | "assert_ne" => {
                let args: Punctuated<syn::Expr, Token![,]> = mac
                    .parse_body_with(Punctuated::parse_terminated)
                    .map_err(TranspileError::Parse)?;
                let mut it = args.iter();
                let first = match it.next() {
                    Some(e) => e,
                    None => return unsupported(&format!("{name}! arguments"), mac.span()),
                };
                if name == "assert_ne" {
                    let second = match it.next() {
                        Some(e) => e,
                        None => return unsupported("assert_ne! arguments", mac.span()),
                    };
                    let (a, aty) = self.expr(first, None)?;
                    let (b, _) = self.expr(second, Some(&aty))?;
                    self.push(
                        indent,
                        &format!("if got, other := {a}, {b}; got == other {{"),
                    );
                    self.push(indent + 1, "t.Errorf(\"got %v, want it to differ\", got)");
                    self.push(indent, "}");
                    return Ok(());
                }
                if let Some((cond, binds)) = self.matches_condition(first)? {
                    self.push(indent, &format!("if !({cond}) {{"));
                    self.push(
                        indent + 1,
                        "t.Errorf(\"value did not match expected variant\")",
                    );
                    self.push(indent, "}");
                    for line in binds {
                        self.push(indent, &line);
                    }
                    return Ok(());
                }
                let (cond, cty) = self.expr(first, Some(&GoType::Bool))?;
                if cty != GoType::Bool {
                    return unsupported("assert! condition (expected bool)", mac.span());
                }
                self.push(indent, &format!("if !({cond}) {{"));
                self.push(indent + 1, "t.Errorf(\"assertion failed\")");
                self.push(indent, "}");
                Ok(())
            }
            "panic" | "unreachable" => {
                let args: Punctuated<syn::Expr, Token![,]> = mac
                    .parse_body_with(Punctuated::parse_terminated)
                    .map_err(TranspileError::Parse)?;
                let msg = match args.first() {
                    Some(syn::Expr::Lit(l)) => match &l.lit {
                        syn::Lit::Str(sl) => escape_go_str(&sl.value()),
                        _ => "panic".to_string(),
                    },
                    _ => "panic".to_string(),
                };
                self.push(indent, &format!("t.Fatalf(\"{msg}\")"));
                Ok(())
            }
            other => unsupported(&format!("macro {other}!"), mac.span()),
        }
    }

    pub(crate) fn expr(
        &mut self,
        e: &syn::Expr,
        expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        match e {
            syn::Expr::Paren(p) => self.expr(&p.expr, expected),
            syn::Expr::Reference(r) if r.mutability.is_some() => {
                let (code, ty) = self.expr(&r.expr, None)?;
                if matches!(ty, GoType::Map(..)) {
                    Ok((code, ty))
                } else {
                    Ok((format!("&{code}"), GoType::Pointer(Box::new(ty))))
                }
            }
            syn::Expr::Reference(r) => self.expr(&r.expr, expected),
            syn::Expr::Lit(l) => self.lit_expr(&l.lit, expected),
            syn::Expr::Path(p) => self.path_expr(p, expected, e.span()),
            syn::Expr::MethodCall(mc)
                if mc.method == "contains"
                    && matches!(peel_parens(&mc.receiver), syn::Expr::Range(_)) =>
            {
                let syn::Expr::Range(r) = peel_parens(&mc.receiver) else {
                    return unsupported("range contains", e.span());
                };
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("contains without argument", e.span()),
                };
                let (v, vty) = self.expr(arg, None)?;
                let base = match &vty {
                    GoType::Pointer(t) => (**t).clone(),
                    other => other.clone(),
                };
                let target = if matches!(vty, GoType::Pointer(_)) {
                    format!("*({v})")
                } else {
                    v
                };
                let lo = match &r.start {
                    Some(x) => self.expr(x, Some(&base))?.0,
                    None => return unsupported("open range", e.span()),
                };
                let hi = match &r.end {
                    Some(x) => self.expr(x, Some(&base))?.0,
                    None => return unsupported("open range", e.span()),
                };
                let cmp = if matches!(r.limits, syn::RangeLimits::Closed(_)) {
                    "<="
                } else {
                    "<"
                };
                Ok((
                    format!("({target} >= {lo} && {target} {cmp} {hi})"),
                    GoType::Bool,
                ))
            }
            syn::Expr::MethodCall(mc) => self.method_call(mc, expected),
            syn::Expr::Call(c) => self.call(c, expected),
            syn::Expr::Macro(m) if last_ident(&m.mac.path) == "matches" => {
                match self.matches_condition(e)? {
                    Some((cond, _)) => Ok((cond, GoType::Bool)),
                    None => self.matches_scalar(&m.mac),
                }
            }
            syn::Expr::Macro(m) => self.macro_expr(&m.mac, expected),
            syn::Expr::Cast(c) => {
                let ty = map_type(&c.ty, self.self_rust_name(), &self.ctx.reg)?;
                let (inner, _) = self.expr(&c.expr, None)?;
                Ok((format!("{}({inner})", ty.render()), ty))
            }
            syn::Expr::Binary(b)
                if matches!(b.op, syn::BinOp::Eq(_) | syn::BinOp::Ne(_))
                    && (is_some_call(&b.right) || is_some_call(&b.left)) =>
            {
                let (opt_side, val_side) = if is_some_call(&b.right) {
                    (&b.left, &b.right)
                } else {
                    (&b.right, &b.left)
                };
                let (opt, oty) = self.expr(opt_side, None)?;
                let base = match &oty {
                    GoType::Pointer(t) => (**t).clone(),
                    other => other.clone(),
                };
                let inner = match val_side.as_ref() {
                    syn::Expr::Call(c) => match c.args.first() {
                        Some(a) => a,
                        None => return unsupported("Some without argument", e.span()),
                    },
                    _ => return unsupported("comparison against Some", e.span()),
                };
                let (val, _) = self.expr(inner, Some(&base))?;
                let held = self.tmp("cmp");
                self.pre(0, format!("{held} := {opt}"));
                self.bind(&held, oty.clone());
                let eq = match &base {
                    GoType::Slice(_) | GoType::Map(..) => {
                        format!("{held} != nil && reflect.DeepEqual(*{held}, {val})")
                    }
                    _ => format!("{held} != nil && *{held} == {val}"),
                };
                let code = if matches!(b.op, syn::BinOp::Ne(_)) {
                    format!("!({eq})")
                } else {
                    eq
                };
                Ok((code, GoType::Bool))
            }
            syn::Expr::Binary(b) => {
                let op = match bin_op_str(&b.op) {
                    Some(op) => op,
                    None => return unsupported("binary operator", e.span()),
                };
                let operand_hint = if is_comparison(op) { None } else { expected };
                let (l, lt) = self.expr(&b.left, operand_hint)?;
                let (r, _) = self.expr(&b.right, Some(&lt))?;
                let ty = if is_comparison(op) { GoType::Bool } else { lt };
                Ok((format!("{l} {op} {r}"), ty))
            }
            syn::Expr::Array(a) => {
                let want = match expected {
                    Some(GoType::Slice(t)) => Some((**t).clone()),
                    _ => None,
                };
                let mut codes = Vec::new();
                let mut elem = want.clone();
                for e in &a.elems {
                    let (code, ty) = self.expr(e, elem.as_ref())?;
                    if elem.is_none() {
                        elem = Some(ty);
                    }
                    codes.push(code);
                }
                let ty = GoType::Slice(Box::new(match elem {
                    Some(t) => t,
                    None => return unsupported("empty array without a known type", e.span()),
                }));
                Ok((format!("{}{{{}}}", ty.render(), codes.join(", ")), ty))
            }
            syn::Expr::Tuple(t) => self.tuple_expr(t, expected),
            syn::Expr::Try(t) => self.try_expr(&t.expr),
            syn::Expr::If(ife) => {
                let out = self.tmp("ifv");
                let ty = self.probe_if_type(ife)?;
                self.pre(0, format!("var {out} {}", ty.render()));
                let saved = std::mem::take(&mut self.prelude);
                let mut nested = Vec::new();
                std::mem::swap(&mut self.prelude, &mut nested);
                self.prelude = saved;
                let sink = Sink::Assign(out.clone());
                self.bind(&out, ty.clone());
                let mut buf = String::new();
                std::mem::swap(&mut self.out, &mut buf);
                self.if_stmt(ife, 0, &sink)?;
                let rendered = std::mem::replace(&mut self.out, buf);
                for line in rendered.lines() {
                    let depth = line.chars().take_while(|c| *c == '\t').count();
                    self.pre(depth, line.trim_start_matches('\t').to_string());
                }
                Ok((out, ty))
            }
            syn::Expr::Unary(u) => match u.op {
                syn::UnOp::Deref(_) => {
                    let (code, ty) = self.expr(&u.expr, expected)?;
                    match ty {
                        GoType::Pointer(inner) => Ok((format!("*{code}"), *inner)),
                        other => Ok((code, other)),
                    }
                }
                syn::UnOp::Not(_) => {
                    let (code, ty) = self.expr(&u.expr, Some(&GoType::Bool))?;
                    if ty != GoType::Bool {
                        return unsupported("negation of a non-boolean", e.span());
                    }
                    Ok((format!("!({code})"), ty))
                }
                syn::UnOp::Neg(_) => {
                    let (code, ty) = self.expr(&u.expr, expected)?;
                    Ok((format!("-{code}"), ty))
                }
                _ => unsupported("unary operator", e.span()),
            },
            syn::Expr::Index(ix) => self.index_expr(ix),
            syn::Expr::Field(f) => self.field_expr(f),
            syn::Expr::Struct(s) => self.struct_expr(s),
            _ => unsupported("expression form", e.span()),
        }
    }

    pub(crate) fn lit_expr(
        &mut self,
        lit: &syn::Lit,
        expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        match lit {
            syn::Lit::Str(s) => Ok((format!("\"{}\"", escape_go_str(&s.value())), GoType::String)),
            syn::Lit::Char(c) => match expected {
                Some(GoType::Rune) | Some(GoType::Byte) => {
                    let ty = expected.cloned().unwrap_or(GoType::Rune);
                    Ok((format!("{}", c.value() as u32), ty))
                }
                _ => Ok((
                    format!("\"{}\"", escape_go_str(&c.value().to_string())),
                    GoType::String,
                )),
            },
            syn::Lit::Int(i) => {
                let ty = expected.cloned().unwrap_or(GoType::Int);
                Ok((i.base10_digits().to_string(), ty))
            }
            syn::Lit::Bool(b) => Ok((b.value.to_string(), GoType::Bool)),
            syn::Lit::Float(f) => Ok((f.base10_digits().to_string(), GoType::Float64)),
            syn::Lit::Byte(b) => Ok((b.value().to_string(), GoType::Byte)),
            syn::Lit::ByteStr(b) => Ok((
                format!("[]byte({:?})", String::from_utf8_lossy(&b.value())),
                GoType::Slice(Box::new(GoType::Byte)),
            )),
            other => unsupported("literal", other.span()),
        }
    }

    pub(crate) fn path_expr(
        &mut self,
        p: &syn::ExprPath,
        expected: Option<&GoType>,
        span: Span,
    ) -> Result<(String, GoType)> {
        let segs: Vec<String> = p
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        if segs.len() == 1 {
            let raw = &segs[0];
            if raw == "self" {
                if let Some(en) = self.self_enum {
                    return Ok(("v".to_string(), GoType::Interface(en.go_name.clone())));
                }
                return unsupported("self outside impl", span);
            }
            if raw == "None"
                && self
                    .resolve_variant(&["Self".to_string(), raw.clone()])
                    .is_none()
            {
                return match expected {
                    Some(t) if t.is_nilable() => Ok((format!("({})(nil)", t.render()), t.clone())),
                    _ => unsupported("None outside nilable context", span),
                };
            }
            if let Some((_, go_name, ty)) = self
                .ctx
                .consts
                .iter()
                .find(|(rust_name, _, _)| rust_name == raw)
            {
                return Ok((go_name.clone(), ty.clone()));
            }
            if let Some(target) = self.self_rust_name() {
                let key = format!("{target}::{raw}");
                if let Some((_, go_name, ty)) = self.ctx.consts.iter().find(|(k, _, _)| k == &key) {
                    return Ok((go_name.clone(), ty.clone()));
                }
            }
            let name = go_keyword_escape(raw);
            if let Some(t) = self.lookup(&name) {
                if let Some(alias) = self.aliases.get(&name) {
                    return Ok((alias.clone(), t));
                }
                return Ok((name, t));
            }
            return unsupported(&format!("unknown identifier {raw}"), span);
        }
        if segs.len() >= 2 && segs[segs.len() - 1] == "None" && segs[segs.len() - 2] == "Option" {
            return match expected {
                Some(t) if t.is_nilable() => Ok((format!("({})(nil)", t.render()), t.clone())),
                _ => unsupported("None outside nilable context", span),
            };
        }
        if segs.len() >= 2 {
            let owner = if segs[segs.len() - 2] == "Self" {
                self.self_rust_name().unwrap_or_default().to_string()
            } else {
                segs[segs.len() - 2].clone()
            };
            let key = format!("{owner}::{}", segs[segs.len() - 1]);
            if let Some((_, go_name, ty)) = self.ctx.consts.iter().find(|(k, _, _)| k == &key) {
                return Ok((go_name.clone(), ty.clone()));
            }
        }
        if let Some((en, vdef)) = self.resolve_variant(&segs) {
            if vdef.fields.is_empty() {
                return if en.has_data {
                    Ok((
                        format!("{}{}{{}}", en.go_name, vdef.name),
                        GoType::Interface(en.go_name.clone()),
                    ))
                } else {
                    Ok((
                        format!("{}{}", en.go_name, vdef.name),
                        GoType::Named(en.go_name.clone()),
                    ))
                };
            }
        }
        unsupported(&format!("path {}", segs.join("::")), span)
    }

    pub(crate) fn method_call(
        &mut self,
        mc: &syn::ExprMethodCall,
        _expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        let method = mc.method.to_string();
        let domain_method = self.ctx.methods.get(&method).cloned().filter(|sig| {
            let Ok(rty) = self.probe_type(&mc.receiver, None) else {
                return false;
            };
            let owner = match &rty {
                GoType::Interface(n) | GoType::Struct(n) | GoType::Named(n) => n.clone(),
                _ => return false,
            };
            sig.self_target
                .as_ref()
                .map(|t| to_go_name(t))
                .is_some_and(|t| t == owner)
        });
        if let Some(sig) = domain_method {
            let (recv, _) = self.expr(&mc.receiver, None)?;
            let mut args = vec![recv];
            for (i, a) in mc.args.iter().enumerate() {
                let (code, _) = self.expr(a, sig.params.get(i))?;
                args.push(code);
            }
            let ret = match sig.ret {
                Some(t) => t,
                None => return unsupported("void method in expression", mc.span()),
            };
            return Ok((format!("{}({})", sig.go_name, args.join(", ")), ret));
        }
        if (method == "unwrap" || method == "expect") && mc.args.len() <= 1 {
            if let Some(res) = self.try_unwrap_result(&mc.receiver)? {
                return Ok(res);
            }
        }
        if method == "is_err" || method == "is_ok" {
            if let Some(res) = self.try_result_predicate(&mc.receiver, &method)? {
                return Ok(res);
            }
        }
        if let Some(result) = self.try_iter_combinator(mc, &method)? {
            return Ok(result);
        }
        if let Some(result) = self.try_combinator(mc, &method)? {
            return Ok(result);
        }
        let (recv, rty) = self.expr(&mc.receiver, None)?;
        match method.as_str() {
            "clone" | "cloned" | "to_owned" | "to_vec" => match rty {
                GoType::Slice(_) => Ok((format!("slices.Clone({recv})"), rty)),
                GoType::Map(..) => Ok((format!("maps.Clone({recv})"), rty)),
                _ => Ok((recv, rty)),
            },
            "to_string" | "copied" | "display" | "to_string_lossy" | "as_os_str" | "iter"
            | "into_iter" | "collect" => Ok((recv, rty)),
            "as_encoded_bytes" => {
                if rty != GoType::String {
                    return unsupported("as_encoded_bytes receiver", mc.span());
                }
                Ok((
                    format!("[]byte({recv})"),
                    GoType::Slice(Box::new(GoType::Byte)),
                ))
            }
            "split" => {
                if rty != GoType::String {
                    return unsupported("split on non-string", mc.span());
                }
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("split without argument", mc.span()),
                };
                let (sep, _) = self.expr(arg, Some(&GoType::String))?;
                Ok((
                    format!("strings.Split({recv}, {sep})"),
                    GoType::Slice(Box::new(GoType::String)),
                ))
            }
            "get" => match rty {
                GoType::Slice(elem) => {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("get without argument", mc.span()),
                    };
                    if let syn::Expr::Range(r) = arg {
                        let lo = match &r.start {
                            Some(e) => self.expr(e, Some(&GoType::Int))?.0,
                            None => "0".to_string(),
                        };
                        let hi = match &r.end {
                            Some(e) => self.expr(e, Some(&GoType::Int))?.0,
                            None => format!("len({recv})"),
                        };
                        let slice_ty = GoType::Slice(elem);
                        return Ok((
                            format!("sliceRange({recv}, {lo}, {hi})"),
                            GoType::Pointer(Box::new(slice_ty)),
                        ));
                    }
                    let (i, _) = self.expr(arg, Some(&GoType::Int))?;
                    Ok((format!("sliceGet({recv}, {i})"), GoType::Pointer(elem)))
                }
                GoType::Map(k, v) => {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("get without argument", mc.span()),
                    };
                    let (key, _) = self.expr(arg, Some(&k))?;
                    Ok((format!("mapGet({recv}, {key})"), GoType::Pointer(v)))
                }
                _ => unsupported("get on non-map", mc.span()),
            },
            "unwrap_or_else" => match rty {
                GoType::Pointer(inner) => {
                    let closure = match mc.args.first() {
                        Some(syn::Expr::Closure(c)) if c.inputs.is_empty() => c,
                        _ => return unsupported("unwrap_or_else argument", mc.span()),
                    };
                    let (body, _) = self.expr(&closure.body, Some(&inner))?;
                    Ok((format!("strOr({recv}, {body})"), *inner))
                }
                _ => unsupported("unwrap_or_else receiver", mc.span()),
            },
            "unwrap_or_default" => match rty {
                GoType::Pointer(inner) => {
                    let zero = inner.zero();
                    Ok((format!("orDefault({recv}, {zero})"), *inner))
                }
                other => Ok((recv, other)),
            },
            "as_str" | "as_ref" | "as_path" | "trim_matches" if mc.args.is_empty() => {
                Ok((recv, rty))
            }
            "len" => match rty {
                GoType::String | GoType::Slice(_) | GoType::Map(..) => {
                    Ok((format!("len({recv})"), GoType::Int))
                }
                _ => unsupported("len on this type", mc.span()),
            },
            "is_empty" => match rty {
                GoType::String | GoType::Slice(_) | GoType::Map(..) => {
                    Ok((format!("len({recv}) == 0",), GoType::Bool))
                }
                _ => unsupported("is_empty on this type", mc.span()),
            },
            "trim" | "trim_start" | "trim_end" | "to_lowercase" | "to_uppercase"
            | "to_ascii_lowercase" | "to_ascii_uppercase" => {
                if rty != GoType::String {
                    return unsupported(&format!("{method} on non-string"), mc.span());
                }
                let go_fn = match method.as_str() {
                    "trim" => "TrimSpace",
                    "trim_start" => "TrimLeft",
                    "trim_end" => "TrimRight",
                    "to_lowercase" | "to_ascii_lowercase" => "ToLower",
                    _ => "ToUpper",
                };
                if matches!(go_fn, "TrimLeft" | "TrimRight") {
                    return Ok((
                        format!("strings.{}({recv}, \" \\t\\n\\r\")", go_fn),
                        GoType::String,
                    ));
                }
                Ok((format!("strings.{go_fn}({recv})"), GoType::String))
            }
            "split_once" | "rsplit_once" => {
                if rty != GoType::String {
                    return unsupported(&format!("{method} on non-string"), mc.span());
                }
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported(&format!("{method} without argument"), mc.span()),
                };
                let (sep, _) = self.expr(arg, Some(&GoType::String))?;
                let elems = vec![GoType::String, GoType::String];
                self.ctx.reg.register_tuple(&elems);
                let helper = if method == "split_once" {
                    "strCut"
                } else {
                    "strRCut"
                };
                Ok((
                    format!("{helper}({recv}, {sep})"),
                    GoType::Pointer(Box::new(GoType::Tuple(elems))),
                ))
            }
            "unwrap" | "expect" => match rty {
                GoType::Pointer(inner) => {
                    let opt = self.tmp("opt");
                    self.pre(0, format!("{opt} := {recv}"));
                    self.pre(0, format!("if {opt} == nil {{"));
                    self.pre(1, "t.Fatalf(\"unwrap on None\")".to_string());
                    self.pre(0, "}".to_string());
                    Ok((format!("*{opt}"), *inner))
                }
                other => Ok((recv, other)),
            },
            "find" => {
                if rty != GoType::String {
                    return unsupported("find on non-string", mc.span());
                }
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("find without argument", mc.span()),
                };
                let (sep, _) = self.expr(arg, Some(&GoType::String))?;
                Ok((
                    format!("strFind({recv}, {sep})"),
                    GoType::Pointer(Box::new(GoType::Int)),
                ))
            }
            "starts_with" | "ends_with" | "contains" => {
                if rty != GoType::String {
                    return unsupported(&format!("{method} on non-string"), mc.span());
                }
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported(&format!("{method} without argument"), mc.span()),
                };
                let (a, _) = self.expr(arg, Some(&GoType::String))?;
                let go_fn = match method.as_str() {
                    "starts_with" => "HasPrefix",
                    "ends_with" => "HasSuffix",
                    _ => "Contains",
                };
                Ok((format!("strings.{go_fn}({recv}, {a})"), GoType::Bool))
            }
            "join" => match rty {
                GoType::Slice(inner) if *inner == GoType::String => {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("join without argument", mc.span()),
                    };
                    let (sep, _) = self.expr(arg, Some(&GoType::String))?;
                    Ok((format!("strings.Join({recv}, {sep})"), GoType::String))
                }
                _ => unsupported("join on non-string-slice", mc.span()),
            },
            "nth" => match rty {
                GoType::Slice(inner) if *inner == GoType::String => {
                    let arg = match mc.args.first() {
                        Some(a) => a,
                        None => return unsupported("nth without argument", mc.span()),
                    };
                    let (n, _) = self.expr(arg, Some(&GoType::Int))?;
                    Ok((
                        format!("sliceNth({recv}, {n})"),
                        GoType::Pointer(Box::new(GoType::String)),
                    ))
                }
                _ => unsupported("nth on this type", mc.span()),
            },
            "ok" if mc.args.is_empty() => Ok((recv, rty)),
            "parse" => {
                let ty = match &mc.turbofish {
                    Some(tf) => match tf.args.first() {
                        Some(syn::GenericArgument::Type(t)) => {
                            map_type(t, self.self_rust_name(), &self.ctx.reg)?
                        }
                        _ => return unsupported("parse without a type", mc.span()),
                    },
                    None => return unsupported("parse without a turbofish type", mc.span()),
                };
                match ty {
                    GoType::Float64 => Ok((
                        format!("parseFloat({recv})"),
                        GoType::Pointer(Box::new(GoType::Float64)),
                    )),
                    GoType::Int => Ok((
                        format!("parseInt({recv})"),
                        GoType::Pointer(Box::new(GoType::Int)),
                    )),
                    other => unsupported(&format!("parse to {}", other.render()), mc.span()),
                }
            }
            "fract" => {
                if rty != GoType::Float64 {
                    return unsupported("fract on non-float", mc.span());
                }
                Ok((format!("({recv} - math.Trunc({recv}))"), GoType::Float64))
            }
            "abs" => Ok((format!("math.Abs({recv})"), GoType::Float64)),
            "is_finite" => Ok((
                format!("(!math.IsInf({recv}, 0) && !math.IsNaN({recv}))"),
                GoType::Bool,
            )),
            "repeat" => {
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("repeat without argument", mc.span()),
                };
                let (n, _) = self.expr(arg, Some(&GoType::Int))?;
                Ok((format!("strings.Repeat({recv}, {n})"), GoType::String))
            }
            "as_bytes" => Ok((
                format!("[]byte({recv})"),
                GoType::Slice(Box::new(GoType::Byte)),
            )),
            "file_name" => {
                if rty != GoType::String {
                    return unsupported("file_name on non-path", mc.span());
                }
                Ok((
                    format!("pathBase({recv})"),
                    GoType::Pointer(Box::new(GoType::String)),
                ))
            }
            "chars" => Ok((
                format!("[]rune({recv})"),
                GoType::Slice(Box::new(GoType::Rune)),
            )),
            "wrapping_mul" => {
                let arg = match mc.args.first() {
                    Some(a) => a,
                    None => return unsupported("wrapping_mul without argument", mc.span()),
                };
                let (a, _) = self.expr(arg, Some(&rty))?;
                Ok((format!("{recv} * {a}"), rty))
            }
            other => unsupported(&format!("method {other}"), mc.span()),
        }
    }

    pub(crate) fn call(
        &mut self,
        c: &syn::ExprCall,
        expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        let path = match &*c.func {
            syn::Expr::Path(p) => p,
            other => return unsupported("indirect call", other.span()),
        };
        let segs: Vec<String> = path
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect();
        let joined = segs.join("::");
        if joined == "Some" {
            let inner = match c.args.first() {
                Some(a) => a,
                None => return unsupported("Some without argument", c.span()),
            };
            let (code, t) = match expected {
                Some(GoType::Pointer(want)) => self.expr(inner, Some(want))?,
                _ => self.expr(inner, expected)?,
            };
            if t.is_nilable() && !matches!(expected, Some(GoType::Pointer(_))) {
                return Ok((code, t));
            }
            return match t {
                GoType::String => Ok((
                    format!("strPtr({code})"),
                    GoType::Pointer(Box::new(GoType::String)),
                )),
                other if is_simple_ident(&code) => {
                    Ok((format!("&{code}"), GoType::Pointer(Box::new(other))))
                }
                other => {
                    let tmp = self.tmp("some");
                    self.pre(0, format!("{tmp} := {code}"));
                    self.bind(&tmp, other.clone());
                    Ok((format!("&{tmp}"), GoType::Pointer(Box::new(other))))
                }
            };
        }
        match joined.as_str() {
            "String::new" => return Ok(("\"\"".to_string(), GoType::String)),
            "std::str::from_utf8" | "str::from_utf8" | "String::from_utf8" => {
                let inner = match c.args.first() {
                    Some(a) => a,
                    None => return unsupported("from_utf8 without argument", c.span()),
                };
                let (code, _) = self.expr(inner, None)?;
                return Ok((
                    format!("utf8Decode({code})"),
                    GoType::Pointer(Box::new(GoType::String)),
                ));
            }
            "u32::try_from" | "u64::try_from" | "usize::try_from" | "i32::try_from" => {
                let inner = match c.args.first() {
                    Some(a) => a,
                    None => return unsupported("try_from without argument", c.span()),
                };
                let target = match joined.split("::").next() {
                    Some("u64") => GoType::Uint64,
                    _ => GoType::Int,
                };
                let (code, _) = self.expr(inner, None)?;
                return Ok((
                    format!("narrow{}({code})", target.render()),
                    GoType::Pointer(Box::new(target)),
                ));
            }
            "u32::from_str_radix"
            | "u64::from_str_radix"
            | "usize::from_str_radix"
            | "i32::from_str_radix" => {
                let (sv, radix) = match (c.args.first(), c.args.get(1)) {
                    (Some(a), Some(b)) => (a, b),
                    _ => return unsupported("from_str_radix arguments", c.span()),
                };
                let (text, _) = self.expr(sv, Some(&GoType::String))?;
                let (base, _) = self.expr(radix, Some(&GoType::Int))?;
                return Ok((
                    format!("parseIntBase({text}, {base})"),
                    GoType::Pointer(Box::new(GoType::Int)),
                ));
            }
            "char::from_u32" => {
                let inner = match c.args.first() {
                    Some(a) => a,
                    None => return unsupported("from_u32 without argument", c.span()),
                };
                let (code, _) = self.expr(inner, Some(&GoType::Int))?;
                return Ok((
                    format!("runeFrom({code})"),
                    GoType::Pointer(Box::new(GoType::Rune)),
                ));
            }
            "Vec::new" => {
                let ty = match expected {
                    Some(t @ GoType::Slice(_)) => t.clone(),
                    _ => return unsupported("Vec::new without a known element type", c.span()),
                };
                return Ok((format!("{}{{}}", ty.render()), ty));
            }
            "String::from" | "Path::new" | "PathBuf::from" | "str::to_string" => {
                let inner = match c.args.first() {
                    Some(a) => a,
                    None => return unsupported("call arguments", c.span()),
                };
                return self.expr(inner, Some(&GoType::String));
            }
            "HashMap::new" => {
                let ty = match expected {
                    Some(t @ GoType::Map(..)) => t.clone(),
                    _ => GoType::Map(Box::new(GoType::String), Box::new(GoType::String)),
                };
                return Ok((format!("{}{{}}", ty.render()), ty));
            }
            name if substitution_for(name).is_some() => {
                let (rust_name, go_name, reason) = match substitution_for(name) {
                    Some(t) => t,
                    None => unreachable!("guarded by substitution_for"),
                };
                let n = match c.args.first() {
                    Some(a) => a,
                    None => return unsupported("call arguments", c.span()),
                };
                let (nc, _) = self.expr(n, Some(&GoType::Int))?;
                self.substitutions.push(Substitution {
                    module: String::new(),
                    rust_name,
                    go_name,
                    reason,
                });
                return Ok((format!("{go_name}({nc})"), GoType::String));
            }
            _ => {}
        }
        if let Some((en, vdef)) = self.resolve_variant(&segs) {
            if !vdef.fields.is_empty() {
                if c.args.len() != vdef.fields.len() {
                    return unsupported("variant constructor arity", c.span());
                }
                let mut fields = Vec::new();
                for (arg, fdef) in c.args.iter().zip(&vdef.fields) {
                    let (code, _) = self.expr(arg, Some(&fdef.ty))?;
                    fields.push(format!("{}: {code}", fdef.go_name));
                }
                return Ok((
                    format!("{}{}{{{}}}", en.go_name, vdef.name, fields.join(", ")),
                    GoType::Interface(en.go_name.clone()),
                ));
            }
        }
        if segs.len() == 1 {
            let local = go_keyword_escape(&segs[0]);
            if let Some(GoType::Func(ptypes, ret)) = self.lookup(&local) {
                let mut args = Vec::new();
                for (i, a) in c.args.iter().enumerate() {
                    let (code, _) = self.expr(a, ptypes.get(i))?;
                    args.push(code);
                }
                return Ok((format!("{local}({})", args.join(", ")), *ret));
            }
        }
        let fn_key = match segs.last() {
            Some(k) => k.clone(),
            None => return unsupported("call target", c.span()),
        };
        if let Some(sig) = self.sig_of_path(&path.path) {
            let mut args = Vec::new();
            for (i, arg) in c.args.iter().enumerate() {
                let (code, _) = self.expr(arg, sig.params.get(i))?;
                args.push(code);
            }
            let call = format!("{}({})", sig.go_name, args.join(", "));
            return match sig.ret {
                Some(t) => Ok((call, t)),
                None => Ok((call, GoType::Unit)),
            };
        }
        if let Some((_, why)) = self.untranslatable.iter().find(|(name, _)| name == &fn_key) {
            return unsupported(
                &format!(
                    "call to test helper {fn_key}, which is outside the subset ({why}); \
                          add a declared substitution or keep this test on the Rust side"
                ),
                c.span(),
            );
        }
        unsupported(&format!("call to {joined}"), c.span())
    }
}

#[cfg(test)]
mod tests {
    use crate::{TranspileError, transpile};

    fn code(src: &str) -> String {
        transpile(src).unwrap().code
    }

    #[test]
    fn snake_case_names_become_pascal_case() {
        let go = code("pub fn expand_variables(v: &str) -> String { v.to_string() }");
        assert!(go.contains("func ExpandVariables(v string) string {"));
    }

    #[test]
    fn if_else_reaches_both_branches() {
        let go = code(
            "pub fn f(a: bool) -> String { if a { \"y\".to_string() } else { \"n\".to_string() } }",
        );
        assert!(go.contains("if a {"));
        assert!(go.contains("return \"y\""));
        assert!(go.contains("} else {"));
        assert!(go.contains("return \"n\""));
    }

    #[test]
    fn a_value_match_without_a_catch_all_is_sealed_with_a_panic() {
        let go = code("pub fn f(a: &str) -> String { match a { \"x\" => \"y\".to_string() } }");
        assert!(go.contains("panic(\"unreachable\")"), "got: {go}");
    }

    #[test]
    fn an_unknown_method_is_rejected_rather_than_guessed() {
        let err = transpile("pub fn f(s: &str) -> String { s.mystery_method() }").unwrap_err();
        assert!(matches!(err, TranspileError::Unsupported { .. }));
    }

    #[test]
    fn an_out_of_subset_construct_reports_its_line() {
        let err = transpile("pub fn f() { let x = async {}; }").unwrap_err();
        match err {
            TranspileError::Unsupported { line, .. } => assert_eq!(line, 1),
            other => panic!("expected Unsupported, got {other:?}"),
        }
    }
}
