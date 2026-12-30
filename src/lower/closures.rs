use crate::go;
use crate::lower::loops::Innermost;
use crate::lower::matching::discard;
use crate::lower::{Lifted, Lowering, ty};
use crate::names::{ExportedName, LocalName};
use crate::program::{
    Block, Call, Callee, ChangedBy, Closure, Copied, Invoked, Kind, Lent, Local, Place, Statement,
    Type,
};

fn called<'s>(locals: &[Local<Type>], source: &'s Closure<Type>) -> Option<&'s ExportedName> {
    let Closure {
        parameters,
        body: Block { statements, value },
        ..
    } = source;
    let call = match (statements.as_slice(), value.as_deref()) {
        ([Statement::Call(call)], None) => call,
        ([], Some(value)) => match &value.kind {
            Kind::Call(call) => call,
            _ => return None,
        },
        _ => return None,
    };
    let Call {
        callee: Callee::Function(Invoked::Plain(name)),
        arguments,
    } = call
    else {
        return None;
    };
    let arguments = arguments.iter().map(|argument| match &argument.kind {
        Kind::Local(local) => Some(*local),
        Kind::MutableBorrow(Lent::Place(Place { root, steps }))
            if steps.is_empty() && argument.ty == locals[root.local().0].ty =>
        {
            Some(root.local())
        }
        _ => None,
    });
    let is_same = arguments.eq(parameters.iter().copied().map(Some));
    is_same.then_some(name)
}

impl Lowering<'_, '_> {
    pub(super) fn is_shared(&self, value: &go::Expr) -> bool {
        let is_shared = |name: &LocalName| {
            let mut named = self.names.iter().filter(|(_, of)| *of == name);
            named.any(|(local, _)| match self.locals[local.0].changed_by {
                ChangedBy::Closures | ChangedBy::AfterANewTarget => true,
                ChangedBy::Nothing | ChangedBy::Statements => false,
            })
        };
        value.any(&|part| match part {
            go::Expr::Local(name) => is_shared(name),
            _ => false,
        })
    }

    pub(super) fn closure(&mut self, source: &Closure<Type>) -> Lifted {
        if let Some(name) = called(self.locals, source) {
            return Lifted {
                before: Vec::new(),
                value: go::Expr::Item(name.clone()),
            };
        }
        let outside = self.names.clone();
        let copies = source.copies.iter().map(|Copied { of, to }| {
            let init = match &self.locals[to.0].ty {
                Type::MutableReference(_) => self.value_of(*of),
                _ => self.value_behind(*of),
            };
            let (name, ty) = self.introduced(*to);
            let discard = discard(self.locals[to.0].usage, &name);
            let copy = go::Statement::Var { name, ty, init };
            [copy].into_iter().chain(discard)
        });
        let before = copies.flatten().collect();
        let copied = source.copies.iter();
        let copied = copied.map(|Copied { of, to }| (*of, self.names[to].clone()));
        self.names.extend(copied.collect::<Vec<_>>());
        let values = self.values.clone();
        let copied = source.copies.iter();
        let copied = copied.filter(|copied| !self.is_pointer(copied.to));
        self.values
            .extend(copied.map(|copied| copied.of).collect::<Vec<_>>());
        let scope = self.scope.enter();
        let loops = std::mem::take(&mut self.loops);
        let innermost = std::mem::replace(&mut self.innermost, Innermost::Loop);
        let parameters = source.parameters.iter();
        let parameters = parameters.map(|parameter| self.introduced(*parameter));
        let parameters = parameters.collect();
        let result = source.result.as_ref();
        let result = result.map(|result| ty(self.support.named, result));
        let body = self.whole_body(&source.body, result.as_ref());
        self.innermost = innermost;
        self.loops = loops;
        self.scope.leave(scope);
        self.values = values;
        self.names = outside;
        let closure = go::Closure {
            parameters,
            result,
            body,
        };
        Lifted {
            before,
            value: go::Expr::Closure(closure),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::lower::lower;
    use crate::modules::ModuleId;
    use crate::names::PackageName;
    use crate::parse::parse;
    use crate::resolve::resolve;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_closure_with_parameters_then_returns_a_function_with_its_body() {
        let cases = [
            (
                "(n: u8)",
                "t(|a| a + n);",
                "T(func(a uint8) uint8 { return add(a, n) })",
            ),
            (
                "(n: u8)",
                "t(|a| h(n));",
                "T(func(a uint8) uint8 { return H(n) })",
            ),
            (
                "(n: u8)",
                "u(w); u(|a| w(a)); u(|_| {});",
                "U(W)
                        U(W)
                        U(func(value uint8) {
                        })",
            ),
            (
                "(o: Option<(u8, bool)>)",
                "let b = o.filter(|&(a, _)| a > 1);",
                "var b Option[Tuple2[uint8, bool]] = filterOption(o, func(value Tuple2[uint8, bool]) bool {
                            var a uint8 = value.Field0
                            return a > 1
                        })
                        _ = b",
            ),
            (
                "(n: u8)",
                "let b = |a: u8| -> u8 { if a > n { return 1; } a }; (b)(1);",
                "var b func(uint8) uint8 = func(a uint8) uint8 {
                            if a > n {
                                return 1
                            }
                            return a
                        }
                        _ = b(1)",
            ),
            (
                "(n: u8)",
                "let b = |a: u8| { w(a); }; b(n); let d = || panic!(\"a\");",
                "var b func(uint8) = W
                        b(n)
                        var d func() = func() {
                            panic(\"a\")
                        }
                        _ = d",
            ),
            (
                "(v: &[u8])",
                "for a in v { let b = |c: u8| { if c > 1 { return } w(c) }; b(*a); }",
                "for _, a := range v {
                            var b func(uint8) = func(c uint8) {
                                if c > 1 {
                                    return
                                }
                                W(c)
                            }
                            b(a)
                        }",
            ),
            (
                "(s: S)",
                "let b = |S(a): S, (c, _): (u8, u8)| a + c; b(s, (1, 2));",
                "var b func(S, Tuple2[uint8, uint8]) uint8 = func(value S, value2 Tuple2[uint8, uint8]) uint8 {
                            var a uint8 = value.Field0
                            var c uint8 = value2.Field0
                            return add(a, c)
                        }
                        _ = b(s, Tuple2[uint8, uint8]{Field0: 1, Field1: 2})",
            ),
            (
                "(a: &impl Fn(u8), b: u8)",
                "a(b); (*a)(b);",
                "a(b)
                        a(b)",
            ),
            (
                "(n: u8)",
                "loop { match n { 1 => { let c = || h(n); break } _ => return } }",
                "loop:
                        for {
                            switch n {
                            case 1:
                                var c func() uint8 = func() uint8 { return H(n) }
                                _ = c
                                break loop
                            default:
                                return
                            }
                        }",
            ),
            (
                "(n: u8)",
                "let mut b = move |mut a: u8| { a += n; a }; b(1);",
                "var b func(uint8) uint8 = func(a uint8) uint8 {
                            a = add(a, n)
                            return a
                        }
                        _ = b(1)",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct S(u8); #[derive(Clone, Copy)] struct P {{ a: u8, b: u8 }} impl P {{ fn add(&mut self, c: u8) {{ self.a += c; }} }}
                fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn h(a: u8) -> u8 {{ a }} fn w(a: u8) {{}} fn i<T>(a: impl Fn(u8) -> T) {{}} fn n2(a: u8, b: u8) -> u8 {{ a }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_a_call_of_its_parameters_then_returns_the_function_it_calls() {
        let cases = [
            (
                "(n: u8)",
                "let b = |a: u8| h(a + 1); let c = |a: u8| b(a); let d = |a: u8, e: u8| h(e);",
                "var b func(uint8) uint8 = func(a uint8) uint8 { return H(add(a, 1)) }
                var c func(uint8) uint8 = func(a uint8) uint8 { return b(a) }
                _ = c
                var d func(uint8, uint8) uint8 = func(a uint8, e uint8) uint8 { return H(e) }
                _ = d",
            ),
            (
                "(n: u8)",
                "t(h);",
                "T(H)",
            ),
            (
                "(n: u8)",
                "t(|a| h(a));",
                "T(H)",
            ),
            (
                "(n: u8)",
                "g(|a: &mut [u8]| c(a)); d(|a: &mut Vec<u8>| c(a));",
                "G(C)
                D(func(a *[]uint8) {
                    C(*a)
                })",
            ),
            (
                "(o: Option<u8>)",
                "let b = o.map(S);",
                "var b Option[S] = mapOption(o, func(value uint8) S { return S{Field0: value} })
                        _ = b",
            ),
            (
                "(o: Option<u8>)",
                "let b = o.map(Some);",
                "var b Option[Option[uint8]] = mapOption(o, func(value uint8) Option[uint8] { return Some(value) })
                        _ = b",
            ),
            (
                "(n: u8)",
                "let b = |a: u8| w(a); i(b); i(&b);",
                "var b func(uint8) = W
                        I(func(value uint8) struct{} {
                            b(value)
                            return struct{}{}
                        })
                        I(func(value uint8) struct{} {
                            b(value)
                            return struct{}{}
                        })",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct S(u8); #[derive(Clone, Copy)] struct P {{ a: u8, b: u8 }} impl P {{ fn add(&mut self, c: u8) {{ self.a += c; }} }}
                fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn h(a: u8) -> u8 {{ a }} fn w(a: u8) {{}} fn i<T>(a: impl Fn(u8) -> T) {{}} fn n2(a: u8, b: u8) -> u8 {{ a }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}}
                fn c(a: &mut [u8]) {{}} fn g(a: impl Fn(&mut [u8])) {{}} fn d(a: impl Fn(&mut Vec<u8>)) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_changed_locals_then_returns_a_copy_only_where_rust_has_one() {
        let cases = [
            (
                "(mut n: u8)",
                "let b = move || n; n += 1; b();",
                "var n2 uint8 = n
                        var b func() uint8 = func() uint8 { return n2 }
                        n = add(n, 1)
                        _ = b()",
            ),
            (
                "(mut n: u8)",
                "let mut b = || n += 1; b();",
                "var b func() = func() {
                            n = add(n, 1)
                        }
                        b()",
            ),
            (
                "(mut s: &str)",
                "let b = || s.len(); s = \"b\"; b();",
                "var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        s = \"b\"
                        _ = b()",
            ),
            (
                "(mut n: u8)",
                "let mut b = move || { n += 1; n }; b();",
                "var n2 uint8 = n
                        var b func() uint8 = func() uint8 {
                            n2 = add(n2, 1)
                            return n2
                        }
                        _ = b()",
            ),
            (
                "(mut v: Vec<u8>)",
                "let mut b = |a: u8| v.push(a); b(1); b(2); v.push(3);",
                "var b func(uint8) = func(a uint8) {
                            v = append(v, a)
                        }
                        b(1)
                        b(2)
                        v = append(v, 3)",
            ),
            (
                "(mut p: P)",
                "let c; p.add({ c = move || p.a; 1 }); c();",
                "var c func() uint8
                        var value uint8
                        {
                            var p2 P = p
                            c = func() uint8 { return p2.A }
                            value = 1
                        }
                        p.Add(value)
                        _ = c()",
            ),
            (
                "(mut n: u8)",
                "let c; n += { c = move || n; 1 }; c();",
                "var c func() uint8
                        var value uint8
                        {
                            var n2 uint8 = n
                            c = func() uint8 { return n2 }
                            value = 1
                        }
                        n = add(n, value)
                        _ = c()",
            ),
            (
                "(mut n: u8)",
                "let c; n = { c = move || n; 1 }; c();",
                "var c func() uint8
                        {
                            var n2 uint8 = n
                            c = func() uint8 { return n2 }
                            n = 1
                        }
                        _ = c()",
            ),
            (
                "(mut n: u8)",
                "let mut c = move || n = 5; c();",
                "var n2 uint8 = n
                        _ = n2
                        var c func() = func() {
                            n2 = 5
                        }
                        c()",
            ),
            (
                "(o: Option<u8>)",
                "match o { Some(mut x) if { let g = move || x; g() > 1 } => { x = 2; } _ => {} }",
                "var option Option[uint8] = o
                        var matched bool
                        if option.some {
                            var x uint8 = option.value
                            var g func() uint8 = func() uint8 { return x }
                            matched = g() > 1
                        }
                        if matched {
                            var x uint8 = option.value
                            _ = x
                            x = 2
                        }",
            ),
            (
                "(mut n: u8, mut m: u8)",
                "let c = move || n; (n, m) = (m, n); c();",
                "var n2 uint8 = n
                        var c func() uint8 = func() uint8 { return n2 }
                        {
                            var value uint8 = m
                            var value2 uint8 = n
                            n = value
                            m = value2
                        }
                        _ = c()",
            ),
            (
                "(mut s: &str)",
                "let mut m = 1; let b = || s.len(); (s, m) = (\"b\", 2); b();",
                "var m int32 = 1
                        _ = m
                        var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        {
                            var value string = \"b\"
                            var value2 int32 = 2
                            s = value
                            m = value2
                        }
                        _ = b()",
            ),
            (
                "(mut s: &str)",
                "let b = || s.len(); for i in 0..2 { b(); s = \"b\"; }",
                "var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        for range int32(2) {
                            _ = b()
                            s = \"b\"
                        }",
            ),
            (
                "(mut s: &str)",
                "let b = || s.len(); let c = || b(); s = \"b\"; c();",
                "var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        var c func() uint = func() uint { return b() }
                        s = \"b\"
                        _ = c()",
            ),
            (
                "(mut s: &str)",
                "let b = || s.len(); b(); s = \"b\";",
                "var b func() uint = func() uint { return uint(len(s)) }
                        _ = b()
                        s = \"b\"",
            ),
            (
                "(mut n: u8)",
                "let b = n; let c = move || n; n = 2; c();",
                "var b uint8 = n
                        _ = b
                        var n2 uint8 = n
                        var c func() uint8 = func() uint8 { return n2 }
                        n = 2
                        _ = c()",
            ),
            (
                "(mut n: u8)",
                "n = 2; let b = move || n; b();",
                "n = 2
                        var b func() uint8 = func() uint8 { return n }
                        _ = b()",
            ),
            (
                "(mut s: &str)",
                "let b = || s.len(); b(); s = \"b\"; let c = || 1; c();",
                "var b func() uint = func() uint { return uint(len(s)) }
                        _ = b()
                        s = \"b\"
                        var c func() int32 = func() int32 { return 1 }
                        _ = c()",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct S(u8); #[derive(Clone, Copy)] struct P {{ a: u8, b: u8 }} impl P {{ fn add(&mut self, c: u8) {{ self.a += c; }} }}
                fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn h(a: u8) -> u8 {{ a }} fn w(a: u8) {{}} fn i<T>(a: impl Fn(u8) -> T) {{}} fn n2(a: u8, b: u8) -> u8 {{ a }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_call_with_closure_that_changes_locals_then_returns_values_in_the_order_of_rust() {
        let cases = [
            (
                "(mut n: u8)",
                "let mut b = |a: u8| { n += a; n }; let c = (b(1), b(2));",
                "var b func(uint8) uint8 = func(a uint8) uint8 {
                            n = add(n, a)
                            return n
                        }
                        var value uint8 = b(1)
                        var c Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: value, Field1: b(2)}
                        _ = c",
            ),
            (
                "(mut n: u8) -> (u8, u8)",
                "let mut b = || { n += 1; n }; (b(), n)",
                "var b func() uint8 = func() uint8 {
                            n = add(n, 1)
                            return n
                        }
                        var value uint8 = b()
                        return Tuple2[uint8, uint8]{Field0: value, Field1: n}",
            ),
            (
                "(mut p: P) -> P",
                "let mut b = |a: u8| { p.b += a; a }; P { a: b(1), ..p }",
                "var b func(uint8) uint8 = func(a uint8) uint8 {
                    p.B = add(p.B, a)
                    return a
                }
                var value uint8 = b(1)
                return P{A: value, B: p.B}",
            ),
            (
                "(mut p: P) -> P",
                "let mut b = |a: u8| { p.b += a; a }; b(1); P { a: h(1), ..p }",
                "var b func(uint8) uint8 = func(a uint8) uint8 {
                    p.B = add(p.B, a)
                    return a
                }
                _ = b(1)
                return P{A: H(1), B: p.B}",
            ),
            (
                "(mut n: u8, o: Option<u8>) -> u8",
                "o.unwrap_or_else(|| { n += 1; n })",
                "return unwrapOptionOrElse(o, func() uint8 {
                            n = add(n, 1)
                            return n
                        })",
            ),
            (
                "(mut n: u8, o: Option<u8>)",
                "let b = n; let c = o.unwrap_or_else(|| { n += 1; n }) + n;",
                "var b uint8 = n
                        _ = b
                        var value uint8 = unwrapOptionOrElse(o, func() uint8 {
                            n = add(n, 1)
                            return n
                        })
                        var c uint8 = add(value, n)
                        _ = c",
            ),
            (
                "(mut n: u8)",
                "let mut b = || { n += 1; n }; let c = n2(b(), b()); let d = b() + b(); let e = b() + h(1);",
                "var b func() uint8 = func() uint8 {
                            n = add(n, 1)
                            return n
                        }
                        var value uint8 = b()
                        var c uint8 = N2(value, b())
                        _ = c
                        var value2 uint8 = b()
                        var d uint8 = add(value2, b())
                        _ = d
                        var e uint8 = add(b(), H(1))
                        _ = e",
            ),
            (
                "(mut v: Vec<u8>, mut i: usize)",
                "let mut b = || { i += 1; 1u8 }; v[0] = b(); v[i] = 1;",
                "var b func() uint8 = func() uint8 {
                            i = add(i, 1)
                            return 1
                        }
                        v[0] = b()
                        v[i] = 1",
            ),
            (
                "(b: bool, mut n: u8)",
                "let c = b && q(move || { n += 1; n }) > 1;",
                "var c bool
                        if b {
                            var n2 uint8 = n
                            c = Q(func() uint8 {
                                n2 = add(n2, 1)
                                return n2
                            }) > 1
                        } else {
                            c = false
                        }
                        _ = c",
            ),
            (
                "(v: Vec<u8>, a: usize) -> (u8, u8, u8)",
                "(h(1), v[a], h(2))",
                "return Tuple3[uint8, uint8, uint8]{Field0: H(1), Field1: elementAt(v, a), Field2: H(2)}",
            ),
            (
                "(mut n: u8) -> (u8, u8, u8)",
                "(n, q(|| { n += 1; n }), n)",
                "var value uint8 = n
                        var value2 uint8 = Q(func() uint8 {
                            n = add(n, 1)
                            return n
                        })
                        return Tuple3[uint8, uint8, uint8]{Field0: value, Field1: value2, Field2: n}",
            ),
            (
                "(mut n: u8) -> (u8, u8)",
                "let mut b = || n += 1; b(); (h(1), n)",
                "var b func() = func() {
                            n = add(n, 1)
                        }
                        b()
                        return Tuple2[uint8, uint8]{Field0: H(1), Field1: n}",
            ),
            (
                "(mut n: u8) -> u8",
                "let mut b = || n += 1; b(); h(1) + n",
                "var b func() = func() {
                            n = add(n, 1)
                        }
                        b()
                        return add(H(1), n)",
            ),
            (
                "(mut v: Vec<u8>, mut i: usize)",
                "v[i] = q(|| { i += 1; 1 });",
                "var value uint8 = Q(func() uint8 {
                            i = add(i, 1)
                            return 1
                        })
                        v[i] = value",
            ),
            (
                "(mut v: Vec<u8>, mut i: usize)",
                "v[i] = q(|| { v.push(1); 1 });",
                "var value uint8 = Q(func() uint8 {
                            v = append(v, 1)
                            return 1
                        })
                        v[i] = value",
            ),
            (
                "(mut n: u8) -> (u8, u8)",
                "let c = |a: u8| a + 1; (q(|| { n += 1; n }), c(n))",
                "var c func(uint8) uint8 = func(a uint8) uint8 { return add(a, 1) }
                        var value uint8 = Q(func() uint8 {
                            n = add(n, 1)
                            return n
                        })
                        return Tuple2[uint8, uint8]{Field0: value, Field1: c(n)}",
            ),
            (
                "(mut n: u8) -> u8",
                "let mut b = || { n += 1; n }; n2(b(), q(move || { n += 1; n }))",
                "var b func() uint8 = func() uint8 {
                            n = add(n, 1)
                            return n
                        }
                        var value uint8 = b()
                        var n2 uint8 = n
                        return N2(value, Q(func() uint8 {
                            n2 = add(n2, 1)
                            return n2
                        }))",
            ),
            (
                "(mut n: u8) -> u8",
                "let mut b = || { n += 1; n }; b() + q(move || { n += 1; n })",
                "var b func() uint8 = func() uint8 {
                            n = add(n, 1)
                            return n
                        }
                        var value uint8 = b()
                        var n2 uint8 = n
                        return add(value, Q(func() uint8 {
                            n2 = add(n2, 1)
                            return n2
                        }))",
            ),
            (
                "(mut n: u8, o: Option<u8>)",
                "match o { Some(a) if q(move || { n += a; n }) > 1 => {} _ => {} }",
                "var option Option[uint8] = o
                        var matched bool
                        if option.some {
                            var n2 uint8 = n
                            matched = Q(func() uint8 {
                                n2 = add(n2, option.value)
                                return n2
                            }) > 1
                        }
                        if matched {
                        }",
            ),
            (
                "(mut n: u8)",
                "while q(move || n) > 1 { n = 1; }",
                "for {
                            var n2 uint8 = n
                            if !(Q(func() uint8 { return n2 }) > 1) {
                                break
                            }
                            n = 1
                        }",
            ),
            (
                "(mut n: u8)",
                "let c = move || (q(|| { n += 1; n }), n);",
                "var n2 uint8 = n
                var c func() Tuple2[uint8, uint8] = func() Tuple2[uint8, uint8] {
                    var value uint8 = Q(func() uint8 {
                        n2 = add(n2, 1)
                        return n2
                    })
                    return Tuple2[uint8, uint8]{Field0: value, Field1: n2}
                }
                _ = c",
            ),
            (
                "(mut n: u8)",
                "n += q(|| { n = 5; 1 });",
                "var value uint8 = Q(func() uint8 {
                            n = 5
                            return 1
                        })
                        n = add(n, value)",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct S(u8); #[derive(Clone, Copy)] struct P {{ a: u8, b: u8 }} impl P {{ fn add(&mut self, c: u8) {{ self.a += c; }} }}
                fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn h(a: u8) -> u8 {{ a }} fn w(a: u8) {{}} fn i<T>(a: impl Fn(u8) -> T) {{}} fn n2(a: u8, b: u8) -> u8 {{ a }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_helper_call_with_closure_then_returns_the_helper_for_its_type() {
        let cases = [
            (
                "(o: Option<u8>)",
                "let b = o.map(|a| a > 1); let c = o.and_then(|a| Some(a)); let d = o.filter(|a| *a > 1); let e = o.unwrap_or_else(|| 1); let g = o.or_else(|| None); let i = o.ok_or_else(|| 'a'); let j = o.is_some_and(|a| a > 1);",
                "var b Option[bool] = mapOption(o, func(a uint8) bool { return a > 1 })
                        _ = b
                        var c Option[uint8] = andThenOption(o, func(a uint8) Option[uint8] { return Some(a) })
                        _ = c
                        var d Option[uint8] = filterOption(o, func(a uint8) bool { return a > 1 })
                        _ = d
                        var e uint8 = unwrapOptionOrElse(o, func() uint8 { return 1 })
                        _ = e
                        var g Option[uint8] = orElseOption(o, func() Option[uint8] { return None[uint8]() })
                        _ = g
                        var i Result[uint8, rune] = okOrElse(o, func() rune { return 'a' })
                        _ = i
                        var j bool = isSomeAnd(o, func(a uint8) bool { return a > 1 })
                        _ = j",
            ),
            (
                "(r: Result<u8, bool>)",
                "let b = r.map(|a| a > 1); let c = r.and_then(|a| Ok(a)); let d = r.map_err(|a| 1u8); let e = r.unwrap_or_else(|a| 1); let g = r.or_else(|a| Err(a)); let i = r.is_ok_and(|a| a > 1);",
                "var b Result[bool, bool] = mapResult(r, func(a uint8) bool { return a > 1 })
                        _ = b
                        var c Result[uint8, bool] = andThenResult(r, func(a uint8) Result[uint8, bool] { return Ok[bool](a) })
                        _ = c
                        var d Result[uint8, uint8] = mapErr(r, func(a bool) uint8 { return 1 })
                        _ = d
                        var e uint8 = unwrapResultOrElse(r, func(a bool) uint8 { return 1 })
                        _ = e
                        var g Result[uint8, bool] = orElseResult(r, func(a bool) Result[uint8, bool] { return Err[uint8](a) })
                        _ = g
                        var i bool = isOkAnd(r, func(a uint8) bool { return a > 1 })
                        _ = i",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct S(u8); #[derive(Clone, Copy)] struct P {{ a: u8, b: u8 }} impl P {{ fn add(&mut self, c: u8) {{ self.a += c; }} }}
                fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn h(a: u8) -> u8 {{ a }} fn w(a: u8) {{}} fn i<T>(a: impl Fn(u8) -> T) {{}} fn n2(a: u8, b: u8) -> u8 {{ a }}
                fn t(a: impl Fn(u8) -> u8) {{}} fn u(a: impl FnMut(u8)) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_a_changing_receiver_then_returns_one_that_changes_the_receiver() {
        let cases = [
            (
                "let mut b = move || self.a += 1; b(); self.a = 2;",
                "var b func() = func() {
                self.A = add(self.A, 1)
                }
                b()
                self.A = 2",
            ),
            (
                "let b = || self.s.len(); self.s = \"b\"; b();",
                "var self2 P = *self
                var b func() uint = func() uint { return uint(len(self2.S)) }
                self.S = \"b\"
                _ = b()",
            ),
            (
                "let b = || g(self); b(); g(self);",
                "var b func() uint8 = func() uint8 { return G(*self) }
                _ = b()
                G(*self)",
            ),
            (
                "let b = || { let c = || g(self) + self.k(); c() + (*self).a };
                if self.a == 1 { self.s = \"b\"; } else { b(); } g(self);",
                "var self2 P = *self
                var b func() uint8 = func() uint8 {
                var c func() uint8 = func() uint8 { return add(G(self2), self2.K()) }
                return add(c(), self2.A)
                }
                if self.A == 1 {
                self.S = \"b\"
                } else {
                _ = b()
                }
                G(*self)",
            ),
            (
                "let c = (q(|| { self.a += 1; 1 }), *self);",
                "var value uint8 = Q(func() uint8 {
                self.A = add(self.A, 1)
                return 1
                })
                var c Tuple2[uint8, P] = Tuple2[uint8, P]{Field0: value, Field1: *self}
                _ = c",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn q(mut a: impl FnMut() -> u8) -> u8 {{ a() }} fn g(p: &P) -> u8 {{ p.a }}
                #[derive(Clone, Copy)] struct P {{ a: u8, s: &'static str }} impl P {{ fn k(&self) -> u8 {{ self.a }} fn f(&mut self) {{ {body} }} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let is_before = |line: &&str| !line.starts_with("func (self *P) F(");
            let lines = file.lines().skip_while(is_before).skip(1);
            let lines = lines.take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_captured_references_that_are_replaced_then_returns_a_copy_only_while_it_is_used()
     {
        let cases = [
            (
                "(mut s: &'static str)",
                "l(|| s.len(), { s = \"b\"; 1 });",
                "var s2 string = s
                        var value uint8
                        {
                            s = \"b\"
                            value = 1
                        }
                        L(func() uint { return uint(len(s2)) }, value)",
            ),
            (
                "(mut s: &'static str)",
                "let b = || s.len(); l(b, { s = \"b\"; 1 });",
                "var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        var value uint8
                        {
                            s = \"b\"
                            value = 1
                        }
                        L(b, value)",
            ),
            (
                "(mut s: &'static str)",
                "let b = |a: u8| s.len(); b({ s = \"b\"; 1 });",
                "var s2 string = s
                        var b func(uint8) uint = func(a uint8) uint { return uint(len(s2)) }
                        var value uint8
                        {
                            s = \"b\"
                            value = 1
                        }
                        _ = b(value)",
            ),
            (
                "(mut r: R)",
                "let b = || r.s.len(); r.set(\"b\"); b();",
                "var r2 R = r
                        var b func() uint = func() uint { return uint(len(r2.S)) }
                        r.Set(\"b\")
                        _ = b()",
            ),
            (
                "(mut r: R)",
                "r.run(|| r.s.len());",
                "var r2 R = r
                        r.Run(func() uint { return uint(len(r2.S)) })",
            ),
            (
                "(mut s: &'static str)",
                "let b = || s.len(); loop { b(); let mut c = || s = \"b\"; c(); }",
                "var s2 string = s
                        var b func() uint = func() uint { return uint(len(s2)) }
                        for {
                            _ = b()
                            var c func() = func() {
                                s = \"b\"
                            }
                            c()
                        }",
            ),
            (
                "(mut r: R)",
                "let b = || r.s.len(); b(); r.set(\"b\");",
                "var b func() uint = func() uint { return uint(len(r.S)) }
                        _ = b()
                        r.Set(\"b\")",
            ),
            (
                "(mut s: &'static str)",
                "l(|| s.len(), 1); s = \"b\";",
                "L(func() uint { return uint(len(s)) }, 1)
                        s = \"b\"",
            ),
        ];
        for (signature, body, expected) in cases {
            let source = format!(
                "struct R {{ s: &'static str }}
                impl R {{ fn set(&mut self, s: &'static str) {{ self.s = s; }} fn run(&mut self, b: impl Fn() -> usize) {{}} }}
                fn l(a: impl Fn() -> usize, b: u8) {{}}
                fn f{signature} {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_mutable_references_then_returns_one_that_changes_what_they_point_to() {
        let cases = [
            (
                "a: &mut u8",
                "let mut c = || *a += 1; c(); *a = 2;",
                "var c func() = func() {
                    *a = add(*a, 1)
                }
                c()
                *a = 2",
            ),
            (
                "a: &mut E",
                "if let E::A(b) = a { let mut c = || *b += 1; c(); }",
                "asEA, isEA := (*a).(EA)
                if isEA {
                    var b *uint8 = &asEA.Field0
                    var c func() = func() {
                        *b = add(*b, 1)
                        *a = asEA
                    }
                    c()
                }",
            ),
            (
                "mut a: u8, mut b: u8",
                "let mut p = &mut a; let mut c = move || *p += 1; c(); p = &mut b; *p = 2;",
                "var p *uint8 = &a
                var p2 *uint8 = p
                var c func() = func() {
                    *p2 = add(*p2, 1)
                }
                c()
                p = &b
                *p = 2",
            ),
            (
                "a: &mut u8",
                "let c = || *a + 1; let d = c(); *a = 2;",
                "var c func() uint8 = func() uint8 { return add(*a, 1) }
                var d uint8 = c()
                _ = d
                *a = 2",
            ),
            (
                "",
                "t(u); t(|a| u(a)); t(|a| *a = 1); t(|&mut a| {});",
                "T(U)
                T(U)
                T(func(a *uint8) {
                    *a = 1
                })
                T(func(value *uint8) {
                    var a uint8 = *value
                    _ = a
                })",
            ),
            (
                "mut a: u8",
                "let mut c = || u(&mut a); c(); a = 1;",
                "var c func() = func() {
                    U(&a)
                }
                c()
                a = 1",
            ),
            (
                "mut a: u8",
                "let p = &mut a; let mut c = |k: u8| { *p += k; k }; let d = (c(1), c(2)); let e = (a, r());",
                "var p *uint8 = &a
                var c func(uint8) uint8 = func(k uint8) uint8 {
                    *p = add(*p, k)
                    return k
                }
                var value uint8 = c(1)
                var d Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: value, Field1: c(2)}
                _ = d
                var e Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: a, Field1: R()}
                _ = e",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "enum E {{ A(u8), N }} fn u(a: &mut u8) {{}} fn t(a: impl Fn(&mut u8)) {{}} fn r() -> u8 {{ 1 }}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_borrowed_places_then_returns_calls_in_the_order_of_rust() {
        let cases = [
            (
                "",
                "y(|a| u(&mut a.n));",
                "Y(func(a *S) {
                    U(&a.N)
                })",
            ),
            (
                "mut a: u8",
                "let p = &mut a; let mut c = |k: u8| { *p += k; k }; let d = (c(1), a);",
                "var p *uint8 = &a
                var c func(uint8) uint8 = func(k uint8) uint8 {
                    *p = add(*p, k)
                    return k
                }
                var value uint8 = c(1)
                var d Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: value, Field1: a}
                _ = d",
            ),
            (
                "mut a: u8",
                "let q = &mut a; let p = &mut *q; let mut c = |k: u8| { *p += k; k }; let d = (c(1), *q);",
                "var q *uint8 = &a
                var p *uint8 = q
                var c func(uint8) uint8 = func(k uint8) uint8 {
                    *p = add(*p, k)
                    return k
                }
                var value uint8 = c(1)
                var d Tuple2[uint8, uint8] = Tuple2[uint8, uint8]{Field0: value, Field1: *q}
                _ = d",
            ),
            (
                "a: &mut u8, v: &mut Vec<u8>, n: u8",
                "let mut c = |k: u8| { *a += k; k }; c(1); v[0] = n * 2;",
                "var c func(uint8) uint8 = func(k uint8) uint8 {
                    *a = add(*a, k)
                    return k
                }
                _ = c(1)
                (*v)[0] = mul(n, 2)",
            ),
            (
                "a: &mut u8",
                "let c = || *a; let d = c(); let e = *a; let q = c();",
                "var c func() uint8 = func() uint8 { return *a }
                var d uint8 = c()
                _ = d
                var e uint8 = *a
                _ = e
                var q uint8 = c()
                _ = q",
            ),
            (
                "mut a: &'static str",
                "let c = || a.len(); set(&mut a); let d = c();",
                "var a2 string = a
                var c func() uint = func() uint { return uint(len(a2)) }
                Set(&a)
                var d uint = c()
                _ = d",
            ),
            (
                "a: u8",
                "let mut b = a; let mut c = move || match b { 1 => {} ref mut m => *m = 2 }; c(); let d = b;",
                "var b uint8 = a
                var b2 uint8 = b
                var c func() = func() {
                    switch b2 {
                    case 1:
                    default:
                        var m *uint8 = &b2
                        *m = 2
                    }
                }
                c()
                var d uint8 = b
                _ = d",
            ),
        ];
        for (parameters, body, expected) in cases {
            let source = format!(
                "struct S {{ n: u8 }} fn u(a: &mut u8) {{}} fn y(a: impl Fn(&mut S)) {{}} fn set(a: &mut &'static str) {{}}
                fn f({parameters}) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }

    #[test]
    fn when_closure_with_references_known_later_then_returns_the_go_of_written_types() {
        let values = [
            "x == y",
            "x != y",
            "x < y",
            "(x >= y, 1)",
            "{ let c = x == y; v(x); v(y); c }",
            "if x == y { x } else { y }",
            "{ let g = || x == y; g() }",
            "{ let g = |z| x == z; g(y) }",
            "{ let g = |z| x < z; g(y) }",
            "{ let g = |z| z > x; g(y) }",
            "{ let z; z = x; z == y }",
            "format!(\"{x} {y:?} {:>3} {0:.1}\", x)",
            "x == &1.5",
            "&1.5 != y",
            "x < &mut 1.5",
            "&mut 1.5 < y",
            "{ let c = x == &1.5; v(x); c }",
            "{ let c = x < &mut 1.5; v(x); c }",
            "{ let c = &mut 1.5 < x; v(x); c }",
        ];
        for value in values {
            let parameters = ["|x: &mut f64, y: &mut f64|", "|x, y|", "|x: &mut f64, y|"];
            let [written, both, second] = parameters.map(|parameters| {
                let source = format!(
                    "fn v(a: &mut f64) {{}} fn f(mut a: f64, mut b: f64) {{ let c = {parameters} {value}; c(&mut a, &mut b); }}"
                );
                let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
                let package = PackageName::Library("p".parse().unwrap());
                lower(&package, &program).files[&ModuleId::ROOT].to_string()
            });
            assert_eq!(both, written, "{value}");
            assert_eq!(second, written, "{value}");
        }
    }

    #[test]
    fn when_closure_with_references_known_later_then_returns_what_reads_the_values() {
        let cases = [
            (
                "let c = |x, y| x == y; c(&mut a, &mut b);",
                "var c func(*uint8, *uint8) bool = func(x *uint8, y *uint8) bool { return *x == *y }
                _ = c(&a, &b)",
            ),
            (
                "let c = |x, y| y != x; c(&mut a, &b);",
                "var c func(*uint8, uint8) bool = func(x *uint8, y uint8) bool { return y != *x }
                _ = c(&a, b)",
            ),
            (
                "let c = |x| println!(\"{x}\"); c(&mut a);",
                "var c func(*uint8) = func(x *uint8) {
                    fmt.Println(*x)
                }
                c(&a)",
            ),
            (
                "let x; x = &mut a; let c = x < &mut b;",
                "var x *uint8
                x = &a
                var c bool = *x < b
                _ = c",
            ),
            (
                "let i = |z| z; let c = |x: &mut u8| *x = 2; c(i(&mut d)); c(&mut d); c(&mut Box::new(b));",
                "var i func(**uint8) **uint8 = func(z **uint8) **uint8 { return z }
                var c func(*uint8) = func(x *uint8) {
                    *x = 2
                }
                var value *uint8
                {
                    var value2 **uint8 = i(&d)
                    value = *value2
                }
                c(value)
                c(d)
                var value2 **uint8 = new(new(b))
                c(new(**value2))",
            ),
            (
                "let c = |x: &_| &a == x && x.is_ascii(); let e = c(&b);",
                "var c func(uint8) bool = func(x uint8) bool { return a == x && x <= '\\x7f' }
                var e bool = c(b)
                _ = e",
            ),
            (
                "let c = |(n, x)| x == &n; w.iter_mut().enumerate().all(c);",
                "var c func(Tuple2[uint, *uint]) bool = func(value Tuple2[uint, *uint]) bool {
                    var n uint = value.Field0
                    var x *uint = value.Field1
                    return *x == n
                }
                allIter(enumerateIter(iterPointers(w)), c)",
            ),
            (
                "let c = |p| { let (n, (x, m)) = p; x == &(n + m) }; w.iter_mut().zip(0..).enumerate().map(c).count();",
                "var c func(Tuple2[uint, Tuple2[*uint, uint]]) bool = func(p Tuple2[uint, Tuple2[*uint, uint]]) bool {
                    var n uint = p.Field0
                    var x *uint = p.Field1.Field0
                    var m uint = p.Field1.Field1
                    return *x == add(n, m)
                }
                countIter(mapIter(enumerateIter(zipIter(iterPointers(w), iterFrom(uint(0)))), c))",
            ),
        ];
        for (body, expected) in cases {
            let source = format!(
                "fn f(mut a: u8, mut b: u8, mut d: Box<u8>, mut w: Vec<usize>) {{ {body} }}"
            );
            let program = resolve(&parse(0, &source).unwrap().items.into()).unwrap();
            let package = format!("p{}", RandomState::new().hash_one("package"));
            let package = PackageName::Library(package.parse().unwrap());
            let file = lower(&package, &program).files[&ModuleId::ROOT].to_string();
            let lines = file.lines().skip_while(|line| !line.starts_with("func F("));
            let lines = lines.skip(1).take_while(|line| *line != "}");
            let found: Vec<&str> = lines.map(str::trim).collect();
            let expected: Vec<&str> = expected.lines().map(str::trim).collect();
            assert_eq!(found, expected, "{body}");
        }
    }
}
