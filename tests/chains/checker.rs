use std::collections::BTreeSet;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

use crate::asks::{Ask, Use, next, once, resumed, uses};
use crate::chains::{
    Adapter, BASES, Elements, Ends, OF_STEP, OverSource, OverVariable, frequent, rare,
};
use crate::listing::{Listing, Set};
use crate::program::{Chain, OverLent, Program, Until};
use crate::tally::{Part, Tally};
use crate::translation::{Translator, Verdict};
use crate::world::{Place, World};

pub struct Node {
    added: Part,
    depth: Place,
    chain: Listed,
}

enum Listed {
    Alone(Rc<OverSource>),
    Lent(OverLent),
}

impl Listed {
    fn gives(&self) -> (Elements, Ends) {
        match self {
            Listed::Alone(chain) => (chain.elements, chain.ends),
            Listed::Lent(OverLent { chain, .. }) => (chain.elements, chain.ends),
        }
    }
}

#[derive(Clone, Copy)]
enum Length {
    Short(Part),
    Medium,
    Long,
}

enum Known<M> {
    Refused,
    Modelled(M),
}

enum Seen {
    Nothing,
    Same,
    Different,
}

const SPLIT: Place = 2;

pub struct Checker {
    listing: Listing,
    translator: Translator,
    adapters: Vec<Adapter>,
    next: Use,
    uses: Vec<Use>,
    resumed: Vec<Vec<Ask>>,
    resumed_from_both_ends: Vec<Vec<Ask>>,
    resumed_counted: Vec<Vec<Ask>>,
}

impl Checker {
    pub fn new(listing: Listing) -> Result<Self, String> {
        let adapters = match listing.set {
            Set::Few => frequent(),
            Set::All => frequent().into_iter().chain(rare()).collect(),
        };
        Ok(Checker {
            listing,
            translator: Translator::new().map_err(|error| error.to_string())?,
            adapters,
            next: once(next()),
            uses: uses(),
            resumed: resumed(Ends::Front),
            resumed_from_both_ends: resumed(Ends::Both),
            resumed_counted: resumed(Ends::Counted),
        })
    }

    fn longer(&self, node: &Node) -> Vec<Node> {
        let depth = node.depth + 1;
        let adapters = self.adapters.iter().enumerate();
        let steps = adapters.filter_map(|(index, adapter)| {
            let step = adapter(node.chain.gives(), depth * OF_STEP)?;
            Some((Part::Adapter(index), step))
        });
        match &node.chain {
            Listed::Alone(chain) => {
                let adapted = steps.map(|(added, step)| Node {
                    added,
                    depth,
                    chain: Listed::Alone(Rc::new(chain.with(step))),
                });
                let lent = [Until::Unasked, Until::One, Until::End].map(|until| Node {
                    added: Part::ByRef(until),
                    depth,
                    chain: Listed::Lent(OverLent {
                        lender: Rc::clone(chain),
                        until,
                        chain: OverVariable::by_ref(chain.elements, chain.ends),
                    }),
                });
                adapted.chain(lent).collect()
            }
            Listed::Lent(OverLent {
                lender,
                until,
                chain,
            }) => {
                let adapted = steps.map(|(added, step)| Node {
                    added,
                    depth,
                    chain: Listed::Lent(OverLent {
                        lender: Rc::clone(lender),
                        until: *until,
                        chain: chain.with(step),
                    }),
                });
                adapted.collect()
            }
        }
    }

    pub fn units(&self) -> Vec<Node> {
        let bases = BASES.iter().enumerate().map(|(index, base)| Node {
            added: Part::Base(index),
            depth: 0,
            chain: Listed::Alone(Rc::new(base(0))),
        });
        let alone: Vec<_> = bases.collect();
        let short: Vec<_> = alone.iter().flat_map(|node| self.longer(node)).collect();
        let split: Vec<_> = short.iter().flat_map(|node| self.longer(node)).collect();
        [alone, short, split].into_iter().flatten().collect()
    }

    pub fn unit(&self, node: &Node) -> Tally {
        let of_node = self.checked(node).unwrap_or_else(|unread| Tally {
            unread: vec![unread],
            ..Tally::default()
        });
        if node.depth < SPLIT || node.depth >= self.listing.depth {
            return of_node;
        }
        let longer = self.longer(node).into_iter();
        longer.fold(of_node, |tally, node| tally.and(self.unit(&node)))
    }

    fn checked(&self, node: &Node) -> Result<Tally, String> {
        let length = match node.depth {
            0 | 1 => Length::Short(node.added),
            2 => Length::Medium,
            3.. => Length::Long,
        };
        match &node.chain {
            Listed::Alone(chain) => self.used(&**chain, (&[()], chain.ends), length),
            Listed::Lent(lent) => {
                let resumed = match lent.lender.ends {
                    Ends::Front => &self.resumed,
                    Ends::Both => &self.resumed_from_both_ends,
                    Ends::Counted => &self.resumed_counted,
                };
                self.used(lent, (resumed, lent.chain.ends), length)
            }
        }
    }

    fn used<C: Chain>(
        &self,
        chain: &C,
        (resumed, ends): (&[C::Resumed], Ends),
        length: Length,
    ) -> Result<Tally, String> {
        let next = Program {
            chain,
            used: &self.next,
            resumed: &C::Resumed::default(),
        };
        let (known, of_chain) = match self.translator.verdict(&next)? {
            Verdict::Modelled { model, helpers } => {
                let of_chain = Tally {
                    accepted: 1,
                    helpers,
                    ..Tally::default()
                };
                (Known::Modelled(model), of_chain)
            }
            Verdict::Refused => {
                let of_chain = Tally {
                    refused: 1,
                    ..Tally::default()
                };
                (Known::Refused, of_chain)
            }
            Verdict::RangeOfASlice => {
                return Err(format!("`next` is no loop over a slice\n{}", next.rust()));
            }
        };
        let uses = self.uses.iter().enumerate();
        let uses = uses.filter(|(_, used)| ends.allows(used.needed));
        let mut programs = uses.flat_map(|(of_use, used)| {
            let resumed = resumed.iter().enumerate();
            resumed.map(move |(of_resumed, resumed)| {
                let parts = [Part::Use(of_use), Part::Resumed(of_resumed)];
                let program = Program {
                    chain,
                    used,
                    resumed,
                };
                (parts, program)
            })
        });
        programs.try_fold(of_chain, |tally, (parts, program)| {
            Ok(tally.and(self.compared(&program, &known, length, parts)?))
        })
    }

    fn differing<C: Chain>(
        &self,
        program: &Program<'_, C>,
        model: &C::Model,
    ) -> Option<Difference> {
        let mut worlds =
            (0..self.listing.inputs).map(|seed| (program.run(seed), program.run_go(model, seed)));
        let (library, go) = worlds.find(|(library, go)| library.trace != go.trace)?;
        Some(Difference { library, go })
    }

    fn compared<C: Chain>(
        &self,
        program: &Program<'_, C>,
        known: &Known<C::Model>,
        length: Length,
        [of_use, of_resumed]: [Part; 2],
    ) -> Result<Tally, String> {
        let seen = match known {
            Known::Refused => Seen::Nothing,
            Known::Modelled(model) => match self.differing(program, model) {
                None => Seen::Same,
                Some(_) => Seen::Different,
            },
        };
        let parts = match (&seen, length) {
            (Seen::Same, Length::Long) => {
                return Ok(Tally {
                    compared: 1,
                    by_next: 1,
                    ..Tally::default()
                });
            }
            (Seen::Nothing | Seen::Different, Length::Long) | (_, Length::Medium) => vec![],
            (_, Length::Short(added)) => vec![added, of_use, of_resumed],
        };
        match self.translator.verdict(program)? {
            Verdict::Refused => {
                let rust = program.rust();
                let refused = Tally {
                    refused_parts: parts.into_iter().map(|part| (part, rust.clone())).collect(),
                    ..Tally::default()
                };
                Ok(match seen {
                    Seen::Nothing => Tally {
                        refused_unseen: 1,
                        ..refused
                    },
                    Seen::Same => Tally {
                        compared: 1,
                        refused_alike: 1,
                        ..refused
                    },
                    Seen::Different => Tally {
                        compared: 1,
                        rightly_refused: 1,
                        ..refused
                    },
                })
            }
            Verdict::RangeOfASlice => Ok(Tally {
                ranges: 1,
                ..Tally::default()
            }),
            Verdict::Modelled { model, helpers } => {
                let difference = self.differing(program, &model);
                let shown =
                    difference.map(|difference| format!("{}\n{difference}", program.rust()));
                Ok(Tally {
                    compared: 1,
                    helpers,
                    accepted_parts: parts.into_iter().collect(),
                    differences: shown.into_iter().collect(),
                    ..Tally::default()
                })
            }
        }
    }
}

struct Difference {
    library: Rc<World>,
    go: Rc<World>,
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
