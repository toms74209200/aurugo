use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;

use aurugo::{Args, Found, Root};

use crate::chains::Drift;
use crate::helpers::{MIRRORED, fingerprint};
use crate::program::{Chain, Program};

type Failure = Box<dyn std::error::Error>;

const REFUSALS: [&str; 11] = [
    "zip or map_while that is asked at its end twice by",
    "take that may give no values over a skip, take, flat_map or flatten before",
    "skip, step_by or take over a zip or map_while that is asked after its end by",
    "&mut of a skip, step_by or take over a zip or map_while before",
    "&mut of a take or enumerate over a zip or map_while before",
    "take from the end over a reversed zip or step_by that is asked at its end by",
    "take or skip that may give no values and is asked by number from its end by",
    "step_by, take, chain, flat_map or flatten over a skip, step_by, take or zip that is asked from both ends by",
    "closure before a skip or zip inside a zip before",
    "closure before a skip that precedes",
    "range without an end in a zip that is asked one time less by",
];

pub struct Translator {
    args: Args,
    root: Root,
}

pub enum Verdict<M> {
    Refused,
    PlainLoop,
    Modelled {
        model: M,
        helpers: BTreeSet<&'static str>,
    },
}

pub struct Translated<'a, C: Chain> {
    pub program: Program<'a, C>,
    start: Option<&'a Translated<'a, C>>,
    verdict: OnceCell<Verdict<C::Model>>,
}

impl<'a, C: Chain> Translated<'a, C> {
    pub fn new(program: Program<'a, C>, start: Option<&'a Self>) -> Self {
        Translated {
            program,
            start,
            verdict: OnceCell::new(),
        }
    }

    pub fn known(&self) -> Option<&Verdict<C::Model>> {
        self.verdict.get()
    }

    pub fn verdict(&self, translator: &Translator) -> Result<&Verdict<C::Model>, String> {
        if let Some(verdict) = self.verdict.get() {
            return Ok(verdict);
        }
        let start = self.start.map(|start| start.verdict(translator));
        let verdict = match start.transpose()? {
            Some(Verdict::Refused) => Verdict::Refused,
            Some(Verdict::PlainLoop | Verdict::Modelled { .. }) | None => {
                translator.verdict(&self.program)?
            }
        };
        Ok(self.verdict.get_or_init(|| verdict))
    }
}

impl Translator {
    pub fn new() -> Result<Self, Failure> {
        let args = ["chains.rs", "out/chains"].map(OsString::from);
        let args = Args::parse(&args)?;
        let root = Path::new("/");
        let root = Root::new(&args.input_name, root, &root.join(&args.outdir));
        Ok(Translator { args, root })
    }

    pub fn verdict<C: Chain>(&self, program: &Program<'_, C>) -> Result<Verdict<C::Model>, String> {
        let rust = program.rust();
        let verdict = self.verdict_on(program, &rust);
        verdict.map_err(|failure| format!("{failure}\n{rust}"))
    }

    fn verdict_on<C: Chain>(
        &self,
        program: &Program<'_, C>,
        rust: &str,
    ) -> Result<Verdict<C::Model>, String> {
        let translation = match aurugo::transpile::<Failure>(&self.args, rust, |_| Ok(None)) {
            Ok(translation) => translation,
            Err(error) => {
                let error = error.to_string();
                let refusals = REFUSALS.map(|refusal| format!(": unsupported: {refusal} `"));
                return match refusals.iter().any(|refusal| error.contains(refusal)) {
                    true => Ok(Verdict::Refused),
                    false => Err(format!(
                        "aurugo refuses a chain for another reason than the rules on iterators have: {error}"
                    )),
                };
            }
        };
        let nothing = |_: &Path| Ok(Found::Nothing);
        let plan = translation.plan::<Failure>(&self.root, BTreeSet::new(), nothing);
        let plan = plan.map_err(|error| format!("aurugo has no plan for the Go: {error}"))?;
        let own: &Path = self.args.file.as_ref();
        let (own, shared): (Vec<_>, Vec<_>) =
            (plan.written.iter()).partition(|(file, _)| AsRef::<Path>::as_ref(file) == own);
        let helpers = shared.into_iter().map(|(file, go)| {
            let file: &Path = file.as_ref();
            helper_in(&file.display().to_string(), go)
        });
        let helpers = helpers.collect::<Result<_, String>>()?;
        let body = own.iter().find_map(|(_, go)| go.split_once("\nfunc F("));
        let (_, body) = body.ok_or("the Go that aurugo writes has no `func F(`")?;
        let names = body.split(|c: char| !c.is_ascii_alphanumeric());
        let names = names.filter_map(|name| {
            let functions = MIRRORED.iter().map(|(function, _)| *function);
            let functions = functions.filter(|name| name.starts_with(char::is_lowercase));
            functions.chain(["i"]).find(|function| *function == name)
        });
        let names: Vec<_> = names.collect();
        if let Some(plain) = program.names_in_a_plain_loop()
            && names.iter().all(|name| plain.contains(name))
        {
            return Ok(Verdict::PlainLoop);
        }
        let model = program.written(&mut names.into_iter().peekable());
        let model = model.map_err(|Drift { modelled, written }| {
            let written = written.unwrap_or("nothing");
            format!("the Go that aurugo writes has {written} where the model has {modelled}")
        })?;
        Ok(Verdict::Modelled { model, helpers })
    }
}

fn helper_in(file: &str, go: &str) -> Result<&'static str, String> {
    let name = file.trim_start_matches("aurugo-").trim_end_matches(".go");
    let code = go.split_once("package chains\n");
    let (_, code) = code.ok_or(format!("the Go in {file} is not of the package chains"))?;
    let found = fingerprint(code);
    let mirrored = MIRRORED.into_iter().find(|(mirrored, _)| *mirrored == name);
    match mirrored {
        Some((name, expected)) if expected == found => Ok(name),
        Some(_) | None => Err(format!(
            "helpers.rs has no `{name}` with the fingerprint {found:#x}. Compare the helper with its mirror before the fingerprint is changed"
        )),
    }
}
