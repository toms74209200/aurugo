use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::asks::{Ask, Use, all_on};
use crate::chains::{Drift, Go, Lent, OverSource, OverVariable, Side, Written, all_written};
use crate::helpers::{Next, values_of};
use crate::library::Variable;
use crate::world::{Event, World};

const SOURCES: [(&str, &str, &str); 4] = [
    ("w", "w.iter()", "Vec<u8>"),
    ("v", "v.iter()", "Vec<u8>"),
    ("o", "o.iter()", "Vec<Option<u8>>"),
    ("l", "l.iter()", "Vec<Vec<u8>>"),
];

pub trait Chain {
    type Resumed: Default;
    type Model;

    fn rust(&self, used: &Use, resumed: &Self::Resumed) -> String;
    fn run(&self, used: &Use, resumed: &Self::Resumed, world: &Rc<World>);
    fn written(
        &self,
        used: &Use,
        resumed: &Self::Resumed,
        written: &mut Written,
    ) -> Result<Self::Model, Drift>;
    fn run_go(&self, model: &Self::Model, used: &Use, resumed: &Self::Resumed, world: &Rc<World>);
    fn names_in_a_plain_loop(&self) -> Option<&'static [&'static str]>;
}

fn use_written<S: Side>(go: &Go<S>, used: &Use, written: &mut Written) -> Result<Go<S>, Drift> {
    all_written(&used.before, written)?;
    let go = go.as_written(written)?;
    all_written(&used.after, written)?;
    Ok(go)
}

impl Chain for OverSource {
    type Resumed = ();
    type Model = Go<Rc<World>>;

    fn rust(&self, used: &Use, (): &()) -> String {
        (used.rust)(&self.rust)
    }

    fn run(&self, used: &Use, (): &(), world: &Rc<World>) {
        (used.std)((self.std)(world).values(), world);
    }

    fn written(&self, used: &Use, (): &(), written: &mut Written) -> Result<Self::Model, Drift> {
        use_written(&self.go, used, written)
    }

    fn run_go(&self, model: &Self::Model, used: &Use, (): &(), world: &Rc<World>) {
        (used.go)(model.start(world), world);
    }

    fn names_in_a_plain_loop(&self) -> Option<&'static [&'static str]> {
        self.go.names_in_a_plain_loop()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Until {
    Unasked,
    One,
    End,
}

pub struct OverLent {
    pub lender: Rc<OverSource>,
    pub until: Until,
    pub chain: OverVariable,
}

pub struct LentModel {
    lender: Go<Rc<World>>,
    chain: Go<Lent<Rc<RefCell<Next>>>>,
}

impl Chain for OverLent {
    type Resumed = Vec<Ask>;
    type Model = LentModel;

    fn rust(&self, used: &Use, resumed: &Vec<Ask>) -> String {
        let asked = match self.until {
            Until::Unasked => "",
            Until::One => "i.next(); ",
            Until::End => "for _ in i.by_ref() {} ",
        };
        let used = (used.rust)(&self.chain.rust);
        let resumed = all_on("i", resumed);
        format!("let mut i = {}; {asked}{used} {resumed}", self.lender.rust)
    }

    fn run(&self, used: &Use, resumed: &Vec<Ask>, world: &Rc<World>) {
        let variable = Variable::from((self.lender.std)(world));
        let given = |value| world.happens(Event::Given(value));
        match self.until {
            Until::Unasked => {}
            Until::One => given(variable.values.borrow_mut().next()),
            Until::End => {
                for value in &mut *variable.values.borrow_mut() {
                    given(Some(value));
                }
            }
        }
        let values = Rc::clone(&variable.values);
        let side = Lent {
            world: Rc::clone(world),
            variable,
        };
        (used.std)((self.chain.std)(&side).values(), world);
        let mut it = values.borrow_mut();
        resumed.iter().for_each(|ask| (ask.std)(&mut it, world));
    }

    fn written(
        &self,
        used: &Use,
        resumed: &Vec<Ask>,
        written: &mut Written,
    ) -> Result<LentModel, Drift> {
        all_written(&["i"], written)?;
        let lender = self.lender.go.as_written(written)?;
        let asked: &[&str] = match self.until {
            Until::Unasked => &[],
            Until::One => &["i"],
            Until::End => &["valuesOf", "i"],
        };
        all_written(asked, written)?;
        let chain = use_written(&self.chain.go, used, written)?;
        resumed.iter().try_for_each(|ask| {
            all_written(ask.helpers, written)?;
            all_written(&["i"], written)
        })?;
        Ok(LentModel { lender, chain })
    }

    fn run_go(&self, model: &LentModel, used: &Use, resumed: &Vec<Ask>, world: &Rc<World>) {
        let mut it = model.lender.start(world);
        let given = |value| world.happens(Event::Given(value));
        match self.until {
            Until::Unasked => {}
            Until::One => given(it.next()),
            Until::End => values_of(&mut it, |value| given(Some(value))),
        }
        let variable = Rc::new(RefCell::new(it));
        let side = Lent {
            world: Rc::clone(world),
            variable: Rc::clone(&variable),
        };
        (used.go)(model.chain.start(&side), world);
        let mut it = variable.borrow_mut();
        resumed.iter().for_each(|ask| (ask.go)(&mut it, world));
    }

    fn names_in_a_plain_loop(&self) -> Option<&'static [&'static str]> {
        None
    }
}

pub struct Program<'a, C: Chain> {
    pub chain: &'a C,
    pub used: &'a Use,
    pub resumed: &'a C::Resumed,
}

impl<C: Chain> Program<'_, C> {
    pub fn rust(&self) -> String {
        let body = self.chain.rust(self.used, self.resumed);
        let sources = SOURCES
            .into_iter()
            .filter(|(_, asked, _)| body.contains(asked));
        let sources = sources.map(|(name, _, ty)| (name, ty));
        let names = body.split(|c: char| !c.is_ascii_alphanumeric());
        let counts = names.filter(|name| {
            let place = name.strip_prefix('n');
            place.is_some_and(|place| place.starts_with(|c: char| c.is_ascii_digit()))
        });
        let counts: BTreeSet<_> = counts.map(|count| (count, "usize")).collect();
        let parameters = sources.chain(counts);
        let parameters = parameters.map(|(name, ty)| format!("{name}: {ty}"));
        let parameters = parameters.collect::<Vec<_>>().join(", ");
        format!("fn f({parameters}) {{ {body} }}")
    }

    pub fn run(&self, seed: u64) -> Rc<World> {
        let world = Rc::new(World::new(seed));
        self.chain.run(self.used, self.resumed, &world);
        world
    }

    pub fn run_go(&self, model: &C::Model, seed: u64) -> Rc<World> {
        let world = Rc::new(World::new(seed));
        self.chain.run_go(model, self.used, self.resumed, &world);
        world
    }

    pub fn written(&self, written: &mut Written) -> Result<C::Model, Drift> {
        let model = self.chain.written(self.used, self.resumed, written)?;
        match written.next() {
            None => Ok(model),
            written @ Some(_) => Err(Drift {
                modelled: "nothing",
                written,
            }),
        }
    }

    pub fn names_in_a_plain_loop(&self) -> Option<&'static [&'static str]> {
        match self.used.before == ["valuesOf"] {
            true => self.chain.names_in_a_plain_loop(),
            false => None,
        }
    }
}
