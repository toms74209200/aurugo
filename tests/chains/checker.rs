use std::cell::LazyCell;
use std::collections::BTreeSet;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

use crate::asks::{Ask, Use, held, next, once, resumed, uses};
use crate::chains::{
    Adapter, BASES, Elements, Ends, OF_STEP, OVER_RANGES, OverSource, OverVariable, frequent, rare,
};
use crate::listing::{Listing, Set};
use crate::program::{Chain, OverLent, Program, Until};
use crate::tally::{Part, Tally};
use crate::translation::{Translated, Translator, Verdict};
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

enum Known<'a, M> {
    Refused,
    OfNext(&'a M),
    OfUse(&'a M),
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
    unasked: Use,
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
            unasked: held(vec![]),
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
        let over_ranges: &[_] = match self.listing.set {
            Set::Few => &[],
            Set::All => &OVER_RANGES,
        };
        let bases = BASES.iter().chain(over_ranges).enumerate();
        let bases = bases.map(|(index, base)| Node {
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
        let of_node = match node.depth < self.listing.shortest {
            true => Tally::default(),
            false => self.checked(node).unwrap_or_else(|unread| Tally {
                unread: vec![unread],
                ..Tally::default()
            }),
        };
        if node.depth < SPLIT || node.depth >= self.listing.longest {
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
            Listed::Alone(chain) => self.used(&**chain, (&[], chain.ends), length),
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
        let nothing = C::Resumed::default();
        let using = |used| Program {
            chain,
            used,
            resumed: &nothing,
        };
        let unasked = Translated::new(using(&self.unasked), None);
        let next = using(&self.next);
        let of_next = self.translator.verdict(&next)?;
        let (known, start, of_chain) = match &of_next {
            Verdict::Modelled { model, helpers } => {
                let of_chain = Tally {
                    accepted: 1,
                    helpers: helpers.clone(),
                    ..Tally::default()
                };
                (Known::OfNext(model), None, of_chain)
            }
            Verdict::Refused => {
                let of_chain = Tally {
                    refused: 1,
                    ..Tally::default()
                };
                (Known::Refused, Some(&unasked), of_chain)
            }
            Verdict::PlainLoop => {
                return Err(format!("`next` is no loop\n{}", next.rust()));
            }
        };
        let uses = self.uses.iter().enumerate();
        let mut uses = uses.filter(|(_, used)| ends.allows(used.needed));
        uses.try_fold(of_chain, |tally, (of_use, used)| {
            let of_use = Part::Use(of_use);
            let alone = Translated::new(using(used), start);
            let of_alone = self.compared(&alone, &known, length, &[of_use])?;
            let known = match alone.known() {
                Some(Verdict::Modelled { model, .. }) => &Known::OfUse(model),
                Some(Verdict::Refused | Verdict::PlainLoop) | None => &known,
            };
            let mut resumed = resumed.iter().enumerate();
            resumed.try_fold(tally.and(of_alone), |tally, (of_resumed, resumed)| {
                let program = Program {
                    resumed,
                    ..using(used)
                };
                let program = Translated::new(program, Some(&alone));
                let parts = [of_use, Part::Resumed(of_resumed)];
                Ok(tally.and(self.compared(&program, known, length, &parts)?))
            })
        })
    }

    fn differing<C: Chain>(
        &self,
        program: &Program<'_, C>,
        model: &C::Model,
    ) -> Option<Difference> {
        let [library, go] = [(), ()].map(|()| Rc::new(World::default()));
        let mut inputs = 0..self.listing.inputs;
        let differs = inputs.any(|seed| {
            library.restart(seed);
            program.run(&library);
            go.restart(seed);
            program.run_go(model, &go);
            library.trace != go.trace
        });
        differs.then_some(Difference { library, go })
    }

    fn compared<C: Chain>(
        &self,
        translated: &Translated<'_, C>,
        known: &Known<'_, C::Model>,
        length: Length,
        parts: &[Part],
    ) -> Result<Tally, String> {
        let program = &translated.program;
        let seen = LazyCell::new(|| match known {
            Known::Refused => Seen::Nothing,
            Known::OfNext(model) | Known::OfUse(model) => match self.differing(program, model) {
                None => Seen::Same,
                Some(_) => Seen::Different,
            },
        });
        let is_enough = match (length, known) {
            (Length::Long, _) | (Length::Medium, Known::OfUse(_)) => matches!(*seen, Seen::Same),
            (Length::Medium, Known::OfNext(_) | Known::Refused) | (Length::Short(_), _) => false,
        };
        if is_enough {
            return Ok(Tally {
                compared: 1,
                by_shorter: 1,
                ..Tally::default()
            });
        }
        let parts: Vec<_> = match length {
            Length::Long | Length::Medium => vec![],
            Length::Short(added) => [&[added], parts].concat(),
        };
        match translated.verdict(&self.translator)? {
            Verdict::Refused => {
                let parts = parts.into_iter().map(|part| (part, program.rust()));
                let refused = Tally {
                    refused_parts: parts.collect(),
                    ..Tally::default()
                };
                Ok(match *seen {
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
            Verdict::PlainLoop => Ok(Tally {
                plain_loops: 1,
                ..Tally::default()
            }),
            Verdict::Modelled { model, helpers } => {
                let difference = self.differing(program, model);
                let shown =
                    difference.map(|difference| format!("{}\n{difference}", program.rust()));
                Ok(Tally {
                    compared: 1,
                    helpers: helpers.clone(),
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
