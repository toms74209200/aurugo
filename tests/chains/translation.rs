use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::Path;

use aurugo::{Args, Found, Root};

use crate::chains::Drift;
use crate::helpers::{MIRRORED, fingerprint};
use crate::program::{Model, Program};

type Failure = Box<dyn std::error::Error>;

pub struct Translator {
    args: Args,
    root: Root,
}

pub enum Verdict {
    Refused,
    Accepted(Accepted),
}

pub enum Accepted {
    WithoutHelpers,
    With {
        model: Model,
        helpers: BTreeSet<&'static str>,
    },
}

impl Translator {
    pub fn new() -> Result<Self, Failure> {
        let args = ["chains.rs", "out/chains"].map(OsString::from);
        let args = Args::parse(&args)?;
        let root = Path::new("/");
        let root = Root::new(&args.input_name, root, &root.join(&args.outdir));
        Ok(Translator { args, root })
    }

    pub fn verdict(&self, program: &Program<'_>) -> Result<Verdict, String> {
        let rust = program.rust();
        let drifted = |found: &dyn Display| {
            format!("the model in tests/chains/ is not the Go that aurugo writes: {found}\n{rust}")
        };
        let translated = aurugo::transpile::<Failure>(&self.args, &rust, |_| Ok(None));
        let Ok(translation) = translated else {
            return Ok(Verdict::Refused);
        };
        let nothing = |_: &Path| Ok(Found::Nothing);
        let plan = translation.plan::<Failure>(&self.root, BTreeSet::new(), nothing);
        let plan = plan.map_err(|error| drifted(&error))?;
        let own: &Path = self.args.file.as_ref();
        let (own, shared): (Vec<_>, Vec<_>) =
            (plan.written.iter()).partition(|(file, _)| AsRef::<Path>::as_ref(file) == own);
        let helpers = shared.into_iter().map(|(file, go)| {
            let file: &Path = file.as_ref();
            let name = file.display().to_string();
            let name = name.trim_start_matches("aurugo-").trim_end_matches(".go");
            let code = go.split_once("package chains\n").map_or("", |(_, code)| code);
            let found = fingerprint(code);
            let mirrored = MIRRORED.into_iter().find(|(mirrored, _)| *mirrored == name);
            match mirrored {
                Some((name, expected)) if expected == found => Ok(name),
                Some(_) | None => Err(drifted(&format!(
                    "helpers.rs mirrors no `{name}` with the fingerprint {found:#x}. Compare the helper with its mirror before the fingerprint is changed"
                ))),
            }
        });
        let helpers = helpers.collect::<Result<_, String>>()?;
        let own = own.iter().filter_map(|(_, go)| go.split_once("\nfunc F("));
        let names = own.flat_map(|(_, body)| body.split(|c: char| !c.is_ascii_alphanumeric()));
        let names = names.filter_map(|name| {
            let functions = MIRRORED.iter().map(|(function, _)| *function);
            let functions = functions.filter(|name| name.starts_with(char::is_lowercase));
            functions.chain(["i"]).find(|function| *function == name)
        });
        let names: Vec<_> = names.collect();
        if names.is_empty() {
            return Ok(Verdict::Accepted(Accepted::WithoutHelpers));
        }
        let model = Model::written(program, &mut names.into_iter().peekable());
        let model = model.map_err(|Drift { modelled, written }| {
            let written = written.unwrap_or("nothing");
            drifted(&format!("it has {written} where the model has {modelled}"))
        })?;
        Ok(Verdict::Accepted(Accepted::With { model, helpers }))
    }
}
