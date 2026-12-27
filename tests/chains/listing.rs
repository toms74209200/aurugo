use crate::world::Place;

pub const USAGE: &str = "usage: chains (few | all) <depth from 2 to 8> <inputs from 1>";

#[derive(Clone, Copy)]
pub enum Set {
    Few,
    All,
}

#[derive(Clone, Copy)]
pub struct Listing {
    pub set: Set,
    pub depth: Place,
    pub inputs: u64,
}

impl Listing {
    pub fn parse(args: &[String]) -> Option<Self> {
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
