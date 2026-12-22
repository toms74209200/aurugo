use crate::contract::*;
use crate::gotype::GoType;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Scalar {
    Str,
    OptStr,
    Bool,
    Int,
    StrSlice,
    StrMap,
}

pub(crate) fn scalar(ty: &GoType) -> Option<Scalar> {
    match ty {
        GoType::String => Some(Scalar::Str),
        GoType::Bool => Some(Scalar::Bool),
        GoType::Int | GoType::Uint64 => Some(Scalar::Int),
        GoType::Pointer(inner) if **inner == GoType::String => Some(Scalar::OptStr),
        GoType::Slice(inner) if **inner == GoType::String => Some(Scalar::StrSlice),
        GoType::Map(k, v) if **k == GoType::String && **v == GoType::String => Some(Scalar::StrMap),
        _ => None,
    }
}

pub(crate) fn rust_observer(s: Scalar, expr: &str) -> String {
    match s {
        Scalar::Str => format!("obs_str(&{expr}.obs_text())"),
        Scalar::OptStr => format!("obs_opt_str({expr})"),
        Scalar::Bool => format!("obs_bool(*{expr})"),
        Scalar::Int => format!("obs_int(*{expr})"),
        Scalar::StrSlice => format!("obs_str_slice({expr})"),
        Scalar::StrMap => format!("obs_str_map({expr})"),
    }
}

pub(crate) fn go_observer(s: Scalar, expr: &str) -> String {
    match s {
        Scalar::Str => format!("obsStr({expr})"),
        Scalar::OptStr => format!("obsOptStr({expr})"),
        Scalar::Bool => format!("obsBool({expr})"),
        Scalar::Int => format!("obsInt({expr})"),
        Scalar::StrSlice => format!("obsStrSlice({expr})"),
        Scalar::StrMap => format!("obsStrMap({expr})"),
    }
}

pub(crate) fn observable_enum(en: &EnumDef) -> bool {
    en.has_data
        && en
            .variants
            .iter()
            .all(|v| v.fields.iter().all(|f| scalar(&f.ty).is_some()))
}

pub(crate) fn rust_fn_name(en: &EnumDef) -> String {
    let mut out = String::from("observe_");
    for (i, c) in en.rust_name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

pub(crate) fn go_fn_name(en: &EnumDef) -> String {
    format!("observe{}", en.go_name)
}

pub(crate) fn rust_definition(en: &EnumDef, rust_path: &str) -> String {
    let mut out = format!(
        "fn {}(v: &{rust_path}) -> String {{\n    match v {{\n",
        rust_fn_name(en)
    );
    for variant in &en.variants {
        let name = &variant.name;
        if variant.fields.is_empty() {
            out.push_str(&format!(
                "        {rust_path}::{name} => \"{name}\".to_string(),\n"
            ));
            continue;
        }
        let named = variant.fields.iter().all(|f| f.rust_name.is_some());
        let binds: Vec<String> = variant
            .fields
            .iter()
            .enumerate()
            .map(|(i, f)| match &f.rust_name {
                Some(n) if named => n.clone(),
                _ => format!("f{i}"),
            })
            .collect();
        let pattern = if named {
            format!("{rust_path}::{name} {{ {} }}", binds.join(", "))
        } else {
            format!("{rust_path}::{name}({})", binds.join(", "))
        };
        let parts: Vec<String> = variant
            .fields
            .iter()
            .zip(&binds)
            .map(|(f, b)| {
                let s = scalar(&f.ty).unwrap_or(Scalar::Str);
                let label = match &f.rust_name {
                    Some(n) if named => format!("{n}="),
                    _ => String::new(),
                };
                format!("format!(\"{label}{{}}\", {})", rust_observer(s, b))
            })
            .collect();
        out.push_str(&format!(
            "        {pattern} => format!(\"{name}({{}})\", vec![{}].join(\", \")),\n",
            parts.join(", ")
        ));
    }
    out.push_str("    }\n}\n");
    out
}

pub(crate) fn go_definition(en: &EnumDef) -> String {
    let mut out = format!(
        "func {}(v {}) string {{\n\tswitch x := v.(type) {{\n",
        go_fn_name(en),
        en.go_name
    );
    for variant in &en.variants {
        let go_variant = format!("{}{}", en.go_name, variant.name);
        out.push_str(&format!("\tcase {go_variant}:\n"));
        if variant.fields.is_empty() {
            out.push_str(&format!("\t\t_ = x\n\t\treturn \"{}\"\n", variant.name));
            continue;
        }
        let parts: Vec<String> = variant
            .fields
            .iter()
            .map(|f| {
                let s = scalar(&f.ty).unwrap_or(Scalar::Str);
                let label = match &f.rust_name {
                    Some(n) if !n.chars().all(|c| c.is_ascii_digit()) => format!("\"{n}=\" + "),
                    _ => String::new(),
                };
                format!("{label}{}", go_observer(s, &format!("x.{}", f.go_name)))
            })
            .collect();
        out.push_str(&format!(
            "\t\treturn \"{}(\" + {} + \")\"\n",
            variant.name,
            parts.join(" + \", \" + ")
        ));
    }
    out.push_str("\t}\n\treturn \"<unknown>\"\n}\n");
    out
}

pub(crate) const RUST_PRELUDE: &str = r###"
fn obs_str(s: &str) -> String {
    let mut out = String::from("\"");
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
    out.push('"');
    out
}

trait ObsText {
    fn obs_text(&self) -> String;
}

impl ObsText for String {
    fn obs_text(&self) -> String {
        self.clone()
    }
}

impl ObsText for str {
    fn obs_text(&self) -> String {
        self.to_string()
    }
}

impl ObsText for std::path::PathBuf {
    fn obs_text(&self) -> String {
        self.display().to_string()
    }
}

impl ObsText for std::path::Path {
    fn obs_text(&self) -> String {
        self.display().to_string()
    }
}

fn obs_opt_str(v: &Option<String>) -> String {
    match v {
        Some(s) => format!("Some({})", obs_str(s)),
        None => "None".to_string(),
    }
}

fn obs_bool(v: bool) -> String {
    v.to_string()
}

fn obs_int(v: usize) -> String {
    v.to_string()
}

fn obs_str_slice(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|s| obs_str(s)).collect();
    format!("[{}]", items.join(", "))
}

fn obs_str_map(v: &HashMap<String, String>) -> String {
    let mut keys: Vec<&String> = v.keys().collect();
    keys.sort();
    let items: Vec<String> = keys
        .iter()
        .map(|k| format!("{}: {}", obs_str(k), obs_str(&v[*k])))
        .collect();
    format!("{{{}}}", items.join(", "))
}
"###;

pub(crate) const GO_PRELUDE: &str = r###"func obsStr(s string) string {
	out := "\""
	for _, c := range s {
		switch c {
		case '\\':
			out += "\\\\"
		case '"':
			out += "\\\""
		case '\n':
			out += "\\n"
		case '\t':
			out += "\\t"
		case '\r':
			out += "\\r"
		default:
			out += string(c)
		}
	}
	return out + "\""
}

func obsOptStr(v *string) string {
	if v == nil {
		return "None"
	}
	return "Some(" + obsStr(*v) + ")"
}

func obsBool(v bool) string {
	if v {
		return "true"
	}
	return "false"
}

func obsInt(v int) string {
	return fmt.Sprintf("%d", v)
}

func obsStrSlice(v []string) string {
	items := make([]string, 0, len(v))
	for _, s := range v {
		items = append(items, obsStr(s))
	}
	return "[" + strings.Join(items, ", ") + "]"
}

func obsStrMap(v map[string]string) string {
	keys := make([]string, 0, len(v))
	for k := range v {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	items := make([]string, 0, len(keys))
	for _, k := range keys {
		items = append(items, obsStr(k)+": "+obsStr(v[k]))
	}
	return "{" + strings.Join(items, ", ") + "}"
}
"###;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gotype::GoType;

    #[test]
    fn when_definitions_with_enum_then_returns_same_variant_labels() {
        let en = EnumDef {
            rust_name: "Command".to_string(),
            go_name: "Command".to_string(),
            has_data: true,
            variants: vec![
                VariantDef {
                    name: "Shell".to_string(),
                    fields: vec![FieldDef {
                        rust_name: Some("name".to_string()),
                        go_name: "Name".to_string(),
                        ty: GoType::Pointer(Box::new(GoType::String)),
                    }],
                },
                VariantDef {
                    name: "Help".to_string(),
                    fields: Vec::new(),
                },
            ],
        };
        let rust = rust_definition(&en, "domain::Command");
        let go = go_definition(&en);
        assert!(rust.contains("\"Shell({})\""), "rust: {rust}");
        assert!(go.contains("\"Shell(\""), "go: {go}");
        assert!(rust.contains("\"Help\""), "rust: {rust}");
        assert!(go.contains("return \"Help\""), "go: {go}");
    }

    #[test]
    fn when_definitions_with_named_field_then_returns_its_label() {
        let en = EnumDef {
            rust_name: "Command".to_string(),
            go_name: "Command".to_string(),
            has_data: true,
            variants: vec![
                VariantDef {
                    name: "Shell".to_string(),
                    fields: vec![FieldDef {
                        rust_name: Some("name".to_string()),
                        go_name: "Name".to_string(),
                        ty: GoType::Pointer(Box::new(GoType::String)),
                    }],
                },
                VariantDef {
                    name: "Help".to_string(),
                    fields: Vec::new(),
                },
            ],
        };
        let rust = rust_definition(&en, "P::Command");
        let go = go_definition(&en);
        assert!(rust.contains("name="), "rust: {rust}");
        assert!(go.contains("\"name=\""), "go: {go}");
    }

    #[test]
    fn when_observable_enum_with_interface_field_then_returns_false() {
        let mut en = EnumDef {
            rust_name: "Command".to_string(),
            go_name: "Command".to_string(),
            has_data: true,
            variants: vec![
                VariantDef {
                    name: "Shell".to_string(),
                    fields: vec![FieldDef {
                        rust_name: Some("name".to_string()),
                        go_name: "Name".to_string(),
                        ty: GoType::Pointer(Box::new(GoType::String)),
                    }],
                },
                VariantDef {
                    name: "Help".to_string(),
                    fields: Vec::new(),
                },
            ],
        };
        en.variants[0].fields[0].ty = GoType::Interface("Other".to_string());
        assert!(!observable_enum(&en));
    }
}
