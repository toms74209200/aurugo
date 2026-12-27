use std::cell::RefCell;
use std::rc::Rc;

use crate::asks::{Ask, Use, all_on};
use crate::chains::{Drift, Go, Iterated, OF_STEP, Side, Written, all_written};
use crate::helpers::values_of;
use crate::library::Variable;
use crate::world::{Event, World};

#[derive(Clone, Copy)]
pub enum Until {
    Unasked,
    One,
    End,
}

#[derive(Clone)]
pub struct Lender {
    pub iterated: Iterated,
    pub until: Until,
}

#[derive(Clone, Copy)]
pub struct Program<'a> {
    pub lender: Option<&'a Lender>,
    pub chain: &'a Iterated,
    pub used: &'a Use,
    pub resumed: &'a [Ask],
}

pub struct Model {
    lender: Option<(Go, Until)>,
    chain: Go,
}

impl From<&Program<'_>> for Model {
    fn from(program: &Program<'_>) -> Self {
        let lender = program.lender;
        Model {
            lender: lender.map(|lender| (lender.iterated.go.clone(), lender.until)),
            chain: program.chain.go.clone(),
        }
    }
}

impl Model {
    pub fn written(program: &Program<'_>, written: &mut Written) -> Result<Self, Drift> {
        let lender = program.lender.map(|lender| {
            all_written(&["i"], written)?;
            let go = lender.iterated.go.as_written(written)?;
            let asked: &[&str] = match lender.until {
                Until::Unasked => &[],
                Until::One => &["i"],
                Until::End => &["valuesOf", "i"],
            };
            all_written(asked, written)?;
            Ok((go, lender.until))
        });
        let lender = lender.transpose()?;
        all_written(&program.used.before, written)?;
        let chain = program.chain.go.as_written(written)?;
        all_written(&program.used.after, written)?;
        program.resumed.iter().try_for_each(|ask| {
            all_written(ask.helper.as_slice(), written)?;
            all_written(&["i"], written)
        })?;
        match written.next() {
            None => Ok(Model { lender, chain }),
            written @ Some(_) => Err(Drift {
                modelled: "nothing",
                written,
            }),
        }
    }

    pub fn run(&self, program: &Program<'_>, seed: u64) -> Rc<World> {
        let world = Rc::new(World::new(seed));
        let given = |value| world.happens(Event::Given(value));
        let variable = self.lender.as_ref().map(|(go, until)| {
            let mut it = go.start(&Side::alone(&world));
            match until {
                Until::Unasked => {}
                Until::One => given(it()),
                Until::End => values_of(&mut it, |value| given(Some(value))),
            }
            Rc::new(RefCell::new(it))
        });
        let world = Rc::clone(&world);
        let side = Side { world, variable };
        (program.used.go)(self.chain.start(&side), &side.world);
        if let Some(variable) = side.variable {
            let mut it = variable.borrow_mut();
            let asks = program.resumed.iter();
            asks.for_each(|ask| (ask.go)(&mut it, &side.world));
        }
        side.world
    }
}

impl Program<'_> {
    pub fn rust(&self) -> String {
        let used = (self.used.rust)(&self.chain.rust);
        let body = match self.lender {
            None => used,
            Some(Lender { iterated, until }) => {
                let asked = match until {
                    Until::Unasked => "",
                    Until::One => "i.next(); ",
                    Until::End => "for _ in i.by_ref() {} ",
                };
                let resumed = all_on("i", self.resumed);
                format!("let mut i = {}; {asked}{used} {resumed}", iterated.rust)
            }
        };
        let counts = (0..OF_STEP * OF_STEP).map(|place| format!("n{place}"));
        let counts = counts.filter(|count| body.contains(&format!("({count})")));
        let counts: String = counts.map(|count| format!(", {count}: usize")).collect();
        format!(
            "fn f(w: Vec<u8>, v: Vec<u8>, o: Vec<Option<u8>>, l: Vec<Vec<u8>>{counts}) {{ {body} }}"
        )
    }

    pub fn run(&self, seed: u64) -> Rc<World> {
        let world = Rc::new(World::new(seed));
        let given = |value| world.happens(Event::Given(value));
        let variable = self.lender.map(|Lender { iterated, until }| {
            let variable = Variable::from((iterated.std)(&Side::alone(&world)));
            match until {
                Until::Unasked => {}
                Until::One => given(variable.values.borrow_mut().next()),
                Until::End => {
                    for value in &mut *variable.values.borrow_mut() {
                        given(Some(value));
                    }
                }
            }
            variable
        });
        let world = Rc::clone(&world);
        let side = Side { world, variable };
        (self.used.std)((self.chain.std)(&side).values(), &side.world);
        if let Some(variable) = side.variable {
            let mut it = variable.values.borrow_mut();
            let asks = self.resumed.iter();
            asks.for_each(|ask| (ask.std)(&mut it, &side.world));
        }
        side.world
    }
}
