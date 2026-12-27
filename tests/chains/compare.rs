#![feature(iter_advance_by, try_trait_v2)]

mod asks;
mod chains;
mod helpers;
mod library;
mod program;
mod translation;
mod world;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Display, Formatter};
use std::num::NonZero;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};

use asks::{Ask, Use, resumed, uses};
use chains::{Adapter, BASES, Elements, Iterated, OF_STEP, frequent, rare};
use helpers::MIRRORED;
use program::{Lender, Model, Program, Until};
use translation::{Accepted, Translator, Verdict};
use world::{Place, World};

const USAGE: &str = "usage: chains (few | all) <depth> <inputs>";
const SHOWN: usize = 3;
const NUMBERS: &str = "(numbers: 0 for the start of the chain, 10, 20 and so on for each step, those that follow for what is inside it, 90 and up for what asks)";

#[derive(Clone, Copy)]
enum Set {
    Few,
    All,
}

#[derive(Clone, Copy)]
struct Listing {
    set: Set,
    depth: Place,
    inputs: u64,
}

impl Listing {
    fn parse(args: &[String]) -> Option<Self> {
        let [set, depth, inputs] = args else {
            return None;
        };
        let set = match set.as_str() {
            "few" => Set::Few,
            "all" => Set::All,
            _ => return None,
        };
        let depth = depth.parse().ok().filter(|depth| (2..=8).contains(depth))?;
        let inputs = inputs.parse().ok().filter(|inputs| *inputs > 0)?;
        Some(Listing { set, depth, inputs })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Base(usize),
    Adapter(usize),
    ByRef,
    Use(usize),
}

#[derive(Default)]
struct Tally {
    accepted: u64,
    refused: u64,
    compared: u64,
    rightly_refused: u64,
    helpers: BTreeSet<&'static str>,
    accepted_parts: BTreeSet<Part>,
    refused_parts: BTreeMap<Part, String>,
    differences: Vec<String>,
    drifts: Vec<String>,
}

impl Tally {
    fn and(self, other: Self) -> Self {
        let shortest = |first: Vec<String>, second: Vec<String>| {
            let mut both = [first, second].concat();
            both.sort_by_key(String::len);
            both.truncate(SHOWN);
            both
        };
        Tally {
            accepted: self.accepted + other.accepted,
            refused: self.refused + other.refused,
            compared: self.compared + other.compared,
            rightly_refused: self.rightly_refused + other.rightly_refused,
            helpers: self.helpers.into_iter().chain(other.helpers).collect(),
            accepted_parts: &self.accepted_parts | &other.accepted_parts,
            refused_parts: self
                .refused_parts
                .into_iter()
                .chain(other.refused_parts)
                .collect(),
            differences: shortest(self.differences, other.differences),
            drifts: shortest(self.drifts, other.drifts),
        }
    }
}

struct Node {
    added: Part,
    depth: Place,
    lender: Option<Lender>,
    chain: Iterated,
}

struct Checker {
    listing: Listing,
    translator: Translator,
    adapters: Vec<Adapter>,
    next: Use,
    uses: Vec<Use>,
    resumed: Vec<Vec<Ask>>,
}

const SHORT: Place = 1;
const SPLIT: Place = 2;

impl Checker {
    fn new(listing: Listing) -> Result<Self, String> {
        let adapters = match listing.set {
            Set::Few => frequent(),
            Set::All => frequent().into_iter().chain(rare()).collect(),
        };
        Ok(Checker {
            listing,
            translator: Translator::new().map_err(|error| error.to_string())?,
            adapters,
            next: asks::once(asks::next()),
            uses: uses(),
            resumed: resumed(),
        })
    }

    fn longer(&self, node: &Node) -> Vec<Node> {
        let depth = node.depth + 1;
        let adapters = self.adapters.iter().enumerate();
        let adapted = adapters.filter_map(|(index, adapter)| {
            Some(Node {
                added: Part::Adapter(index),
                depth,
                lender: node.lender.clone(),
                chain: adapter(&node.chain, depth * OF_STEP)?,
            })
        });
        let lent = [Until::Unasked, Until::One, Until::End].map(|until| Node {
            added: Part::ByRef,
            depth,
            lender: Some(Lender {
                iterated: node.chain.clone(),
                until,
            }),
            chain: Iterated::by_ref(node.chain.elements),
        });
        let lent = lent.into_iter().filter(|_| node.lender.is_none());
        adapted.chain(lent).collect()
    }

    fn units(&self) -> Vec<Node> {
        let bases = BASES.iter().enumerate().map(|(index, base)| Node {
            added: Part::Base(index),
            depth: 0,
            lender: None,
            chain: base(0),
        });
        let alone: Vec<_> = bases.collect();
        let short: Vec<_> = alone.iter().flat_map(|node| self.longer(node)).collect();
        let split: Vec<_> = short.iter().flat_map(|node| self.longer(node)).collect();
        [alone, short, split].into_iter().flatten().collect()
    }

    fn unit(&self, node: &Node) -> Tally {
        let of_node = self.checked(node).unwrap_or_else(|drift| Tally {
            drifts: vec![drift],
            ..Tally::default()
        });
        if node.depth < SPLIT || node.depth >= self.listing.depth {
            return of_node;
        }
        let longer = self.longer(node).into_iter();
        longer.fold(of_node, |tally, node| tally.and(self.unit(&node)))
    }

    fn checked(&self, node: &Node) -> Result<Tally, String> {
        let is_short = node.depth <= SHORT;
        if !is_short && node.chain.elements != Elements::Values {
            return Ok(Tally::default());
        }
        let lender = node.lender.as_ref();
        let chain = &node.chain;
        let program = |used, resumed| Program {
            lender,
            chain,
            used,
            resumed,
        };
        let next = program(&self.next, &[]);
        let (known, helpers) = match self.translator.verdict(&next)? {
            Verdict::Accepted(Accepted::With { model, helpers }) => (Some(model), helpers),
            Verdict::Accepted(Accepted::WithoutHelpers) | Verdict::Refused => {
                (None, BTreeSet::new())
            }
        };
        let of_chain = Tally {
            accepted: known.is_some().into(),
            refused: known.is_none().into(),
            helpers,
            ..Tally::default()
        };
        let resumed = match lender {
            None => &self.resumed[..1],
            Some(_) => &self.resumed[..],
        };
        let uses = self.uses.iter().enumerate();
        let mut programs = uses.flat_map(|(index, used)| {
            let parts = [node.added, Part::Use(index)];
            let programs = resumed.iter().map(move |resumed| program(used, resumed));
            programs.map(move |program| (parts, program))
        });
        programs.try_fold(of_chain, |tally, (parts, program)| {
            let parts = if is_short { &parts[..] } else { &[] };
            Ok(tally.and(self.compared(&program, known.as_ref(), parts)?))
        })
    }

    fn differing(&self, program: &Program<'_>, model: &Model) -> Option<Difference> {
        let mut worlds =
            (0..self.listing.inputs).map(|seed| (program.run(seed), model.run(program, seed)));
        let (library, go) = worlds.find(|(library, go)| library.trace != go.trace)?;
        Some(Difference { library, go })
    }

    fn compared(
        &self,
        program: &Program<'_>,
        known: Option<&Model>,
        parts: &[Part],
    ) -> Result<Tally, String> {
        let compared = Tally {
            compared: 1,
            ..Tally::default()
        };
        let difference = known.map(|model| self.differing(program, model));
        if let (Some(None), []) = (&difference, parts) {
            return Ok(compared);
        }
        let parts = parts.iter().copied();
        match self.translator.verdict(program)? {
            Verdict::Refused => {
                let rust = program.rust();
                Ok(Tally {
                    rightly_refused: difference.flatten().is_some().into(),
                    refused_parts: parts.map(|part| (part, rust.clone())).collect(),
                    ..compared
                })
            }
            Verdict::Accepted(Accepted::WithoutHelpers) => Ok(compared),
            Verdict::Accepted(Accepted::With { model, helpers }) => {
                let difference = self.differing(program, &model);
                let shown =
                    difference.map(|difference| format!("{}\n{difference}", program.rust()));
                Ok(Tally {
                    helpers,
                    accepted_parts: parts.collect(),
                    differences: shown.into_iter().collect(),
                    ..compared
                })
            }
        }
    }
}

struct Difference {
    library: std::rc::Rc<World>,
    go: std::rc::Rc<World>,
}

impl Display for Difference {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let input: BTreeSet<_> = self.library.input.borrow().iter().copied().collect();
        writeln!(f, "  where {}", listed(input))?;
        writeln!(f, "  Rust: {}", listed(self.library.trace.borrow().iter()))?;
        write!(f, "  Go:   {}", listed(self.go.trace.borrow().iter()))
    }
}

fn listed(parts: impl IntoIterator<Item: Display>) -> String {
    let parts = parts.into_iter().map(|part| part.to_string());
    parts.collect::<Vec<_>>().join(", ")
}

fn compared(listing: Listing) -> Result<Tally, String> {
    let following = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let work = || -> Result<Tally, String> {
        let checker = Checker::new(listing)?;
        let units = checker.units();
        let taken = std::iter::from_fn(|| units.get(following.fetch_add(1, Ordering::Relaxed)));
        Ok(taken.fold(Tally::default(), |tally, node| {
            tally.and(checker.unit(node))
        }))
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
        let mut tallies = threads.into_iter().map(|thread| {
            thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        tallies.try_fold(Tally::default(), |tally, other| Ok(tally.and(other?)))
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(listing) = Listing::parse(&args) else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let tally = match compared(listing) {
        Ok(tally) => tally,
        Err(error) => {
            eprintln!("chains: {error}");
            return ExitCode::from(2);
        }
    };
    println!(
        "{} chains accepted, {} refused; {} ways to use them compared, of which {} differ from the library and are refused",
        tally.accepted, tally.refused, tally.compared, tally.rightly_refused
    );
    let differences = tally.differences.into_iter();
    let differences = differences.map(|shown| {
        format!("Go gives other results or another order of calls than the library:\n{shown}\n  {NUMBERS}")
    });
    let refused = tally.refused_parts.into_iter();
    let refused = refused.filter(|(part, _)| !tally.accepted_parts.contains(part));
    let refused = refused.take(SHOWN).map(|(_, rust)| {
        format!("aurugo refuses every short chain with the last step or the use of this one, so nothing is compared for it:\n{rust}")
    });
    let unused = MIRRORED
        .iter()
        .filter(|(name, _)| !tally.helpers.contains(name));
    let unused = unused.map(|(name, _)| {
        format!("no accepted chain has the helper `{name}` that helpers.rs mirrors")
    });
    let unused = unused.filter(|_| matches!(listing.set, Set::All));
    let nothing = (tally.accepted == 0).then(|| "aurugo refuses every chain".to_string());
    let failures = nothing
        .into_iter()
        .chain(tally.drifts)
        .chain(differences)
        .chain(refused)
        .chain(unused);
    let failures = failures.map(|failure| println!("FAIL {failure}")).count();
    match failures {
        0 => ExitCode::SUCCESS,
        1.. => ExitCode::FAILURE,
    }
}
