use crate::world::Place;

pub const USAGE: &str =
    "usage: chains (few | all) <shortest> <longest from 2 to 8> <inputs from 1>";

#[derive(Clone, Copy)]
pub enum Set {
    Few,
    All,
}

#[derive(Clone, Copy)]
pub struct Listing {
    pub set: Set,
    pub shortest: Place,
    pub longest: Place,
    pub inputs: u64,
}

impl Listing {
    pub fn parse(args: &[String]) -> Option<Self> {
        let [set, shortest, longest, inputs] = args else {
            return None;
        };
        let set = match set.as_str() {
            "few" => Set::Few,
            "all" => Set::All,
            _ => return None,
        };
        let longest = longest.parse().ok();
        let longest = longest.filter(|longest| (2..=8).contains(longest))?;
        let shortest = shortest.parse().ok();
        let shortest = shortest.filter(|shortest| *shortest <= longest)?;
        let inputs = inputs.parse().ok().filter(|inputs| *inputs > 0)?;
        Some(Listing {
            set,
            shortest,
            longest,
            inputs,
        })
    }
}
