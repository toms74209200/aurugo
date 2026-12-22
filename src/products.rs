use proc_macro2::Span;
use syn::spanned::Spanned;

use crate::contract::*;
use crate::gotype::{GoType, tuple_go_name};

pub(crate) fn render_fields(fields: &[FieldDef]) -> String {
    let width = fields.iter().map(|f| f.go_name.len()).max().unwrap_or(0);
    let mut out = String::new();
    for f in fields {
        out.push_str(&format!(
            "\t{:<width$} {}\n",
            f.go_name,
            f.ty.render(),
            width = width
        ));
    }
    out
}

pub(crate) fn emit_struct(out: &mut String, sd: &StructDef) {
    if sd.fields.is_empty() {
        out.push_str(&format!("type {} struct{{}}\n\n", sd.go_name));
        return;
    }
    out.push_str(&format!("type {} struct {{\n", sd.go_name));
    out.push_str(&render_fields(&sd.fields));
    out.push_str("}\n\n");
}

impl<'a> Emitter<'a> {
    pub(crate) fn field_of(&self, ty: &GoType, key: &str, span: Span) -> Result<FieldDef> {
        let go_name = match ty {
            GoType::Struct(n) => n,
            _ => return unsupported("field access on non-struct", span),
        };
        let sd = match self.ctx.struct_by_go_name(go_name) {
            Some(s) => s,
            None => return unsupported(&format!("unknown struct {go_name}"), span),
        };
        match sd
            .fields
            .iter()
            .find(|f| f.rust_name.as_deref() == Some(key))
        {
            Some(f) => Ok(f.clone()),
            None => unsupported(&format!("field {key} on {go_name}"), span),
        }
    }

    pub(crate) fn field_expr(&mut self, f: &syn::ExprField) -> Result<(String, GoType)> {
        let (base, bty) = self.expr(&f.base, None)?;
        let key = match &f.member {
            syn::Member::Named(id) => id.to_string(),
            syn::Member::Unnamed(i) => i.index.to_string(),
        };
        if let GoType::Tuple(elems) = &bty {
            let idx: usize = key.parse().unwrap_or(usize::MAX);
            return match elems.get(idx) {
                Some(t) => Ok((format!("{base}.F{idx}"), t.clone())),
                None => unsupported("tuple index out of range", f.span()),
            };
        }
        let fdef = self.field_of(&bty, &key, f.span())?;
        Ok((format!("{base}.{}", fdef.go_name), fdef.ty))
    }

    pub(crate) fn struct_expr(&mut self, s: &syn::ExprStruct) -> Result<(String, GoType)> {
        if s.rest.is_some() {
            return unsupported("struct update syntax", s.span());
        }
        let segs: Vec<String> = s
            .path
            .segments
            .iter()
            .map(|g| g.ident.to_string())
            .collect();
        if let Some((en, vdef)) = self.resolve_variant(&segs) {
            let mut fields = Vec::new();
            for fv in &s.fields {
                let key = match &fv.member {
                    syn::Member::Named(id) => id.to_string(),
                    syn::Member::Unnamed(i) => i.index.to_string(),
                };
                let fdef = match vdef
                    .fields
                    .iter()
                    .find(|d| d.rust_name.as_deref() == Some(key.as_str()))
                {
                    Some(d) => d,
                    None => return unsupported(&format!("field {key}"), fv.span()),
                };
                let (code, _) = self.expr(&fv.expr, Some(&fdef.ty))?;
                fields.push(format!("{}: {code}", fdef.go_name));
            }
            return Ok((
                format!("{}{}{{{}}}", en.go_name, vdef.name, fields.join(", ")),
                GoType::Interface(en.go_name.clone()),
            ));
        }
        let rust_name = match segs.last() {
            Some(n) => n.clone(),
            None => return unsupported("struct literal path", s.span()),
        };
        let sd = match self.ctx.structs.iter().find(|d| d.rust_name == rust_name) {
            Some(d) => d.clone(),
            None => return unsupported(&format!("struct {rust_name}"), s.span()),
        };
        let mut fields = Vec::new();
        for fv in &s.fields {
            let key = match &fv.member {
                syn::Member::Named(id) => id.to_string(),
                syn::Member::Unnamed(i) => i.index.to_string(),
            };
            let fdef = match sd
                .fields
                .iter()
                .find(|d| d.rust_name.as_deref() == Some(key.as_str()))
            {
                Some(d) => d,
                None => return unsupported(&format!("field {key}"), fv.span()),
            };
            let (code, _) = self.expr(&fv.expr, Some(&fdef.ty))?;
            fields.push(format!("{}: {code}", fdef.go_name));
        }
        Ok((
            format!("{}{{{}}}", sd.go_name, fields.join(", ")),
            GoType::Struct(sd.go_name),
        ))
    }

    pub(crate) fn tuple_expr(
        &mut self,
        t: &syn::ExprTuple,
        expected: Option<&GoType>,
    ) -> Result<(String, GoType)> {
        if t.elems.is_empty() {
            return unsupported("unit value", t.span());
        }
        let want: Option<Vec<GoType>> = match expected {
            Some(GoType::Tuple(ts)) if ts.len() == t.elems.len() => Some(ts.clone()),
            _ => None,
        };
        let mut codes = Vec::new();
        let mut tys = Vec::new();
        for (i, e) in t.elems.iter().enumerate() {
            let hint = want.as_ref().and_then(|ts| ts.get(i));
            let (code, ty) = self.expr(e, hint)?;
            codes.push(code);
            tys.push(ty);
        }
        self.ctx.reg.register_tuple(&tys);
        let name = tuple_go_name(&tys);
        let fields: Vec<String> = codes
            .iter()
            .enumerate()
            .map(|(i, c)| format!("F{i}: {c}"))
            .collect();
        Ok((
            format!("{name}{{{}}}", fields.join(", ")),
            GoType::Tuple(tys),
        ))
    }
}

#[cfg(test)]
mod tests {
    use crate::transpile;

    fn code(src: &str) -> String {
        transpile(src).unwrap().code
    }

    fn field(go: &str, name: &str) -> Option<String> {
        go.lines()
            .map(|l| l.trim())
            .find(|l| l.starts_with(name) && l.len() > name.len())
            .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
    }

    #[test]
    fn struct_fields_become_exported_go_fields() {
        let go = code("pub struct Build { pub docker_file: String, pub target: Option<String> }");
        assert!(go.contains("type Build struct {"));
        assert_eq!(
            field(&go, "DockerFile").as_deref(),
            Some("DockerFile string")
        );
        assert_eq!(field(&go, "Target").as_deref(), Some("Target *string"));
    }

    #[test]
    fn tuple_becomes_a_generated_struct_named_after_its_elements() {
        let go =
            code("pub fn pair(a: &str) -> (String, String) { (a.to_string(), a.to_string()) }");
        assert!(go.contains("TupleStringString"), "got: {go}");
    }

    #[test]
    fn tuple_destructuring_reads_positional_fields() {
        let go = code(
            "pub fn first(a: &str) -> String { let (x, _y) = (a.to_string(), a.to_string()); x }",
        );
        assert!(go.contains(".F0"), "got: {go}");
    }
}
