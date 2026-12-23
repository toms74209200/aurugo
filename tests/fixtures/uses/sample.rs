use std::collections::HashMap as Counts;
use std::ops::{Add, Mul as Times};

use animals::{self as zoo, Animal, Animal::*, Loud as _};
use counting::{count, inner::{self, deeper::*}, total as sum};
pub use farm::*;

pub mod animals {
    pub use self::Animal::{Cat, Dog as Hound};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum Animal {
        Cat,
        Dog,
        Bird(u8),
        Fish { fins: u8 },
    }

    pub trait Loud {
        fn volume(&self) -> u8;
    }

    impl Loud for Animal {
        fn volume(&self) -> u8 {
            use_everything(self)
        }
    }

    fn use_everything(animal: &Animal) -> u8 {
        match animal {
            Cat => 3,
            Hound => 9,
            Animal::Bird(volume) => *volume,
            Animal::Fish { .. } => 0,
        }
    }
}

pub mod counting {
    use super::*;

    pub fn count(animals: &[Animal]) -> Counts<Animal, u8> {
        let mut counts = Counts::new();
        for animal in animals {
            let count = match counts.get(animal) {
                Some(count) => *count,
                None => 0,
            };
            counts.insert(*animal, count + 1);
        }
        counts
    }

    pub fn total(farm: &Farm) -> u8 {
        let mut total = 0;
        for _animal in &farm.animals {
            total += 1;
        }
        total
    }

    pub mod inner {
        pub fn one() -> u8 {
            1
        }

        pub mod deeper {
            use super::super::super::farm::Farm;
            use super::one as single;

            pub fn two() -> u8 {
                single() + super::one()
            }

            pub fn is_empty(farm: &Farm) -> bool {
                farm.animals.is_empty()
            }
        }
    }
}

pub mod farm {
    use super::zoo::Animal::{self as Kind};

    pub use cycle::*;

    #[derive(Debug)]
    pub struct Farm {
        pub animals: Vec<Kind>,
    }

    pub mod cycle {
        pub use super::*;

        pub fn farm_of(animal: Kind) -> Farm {
            Farm {
                animals: vec![animal],
            }
        }
    }
}

pub mod stars {
    pub use super::counting::inner::{one as chosen, one as other};
}

pub mod choice {
    use super::counting::inner::deeper::two as chosen;
    use super::stars::*;

    fn other() -> u8 {
        9
    }

    pub fn both() -> u8 {
        chosen() * 10 + other()
    }
}

pub fn squared_sum<T: Copy + Add<Output = T> + Times<Output = T>>(a: T, b: T) -> T {
    let sum = a + b;
    sum * sum
}

pub fn farms() -> Vec<Farm> {
    vec![
        farm_of(Cat),
        farm_of(zoo::Hound),
        Farm {
            animals: vec![Bird(7), Fish { fins: 2 }, Bird(7)],
        },
        Farm { animals: Vec::new() },
    ]
}

pub fn volumes(farm: &Farm) -> Vec<u8> {
    let mut volumes = Vec::new();
    for animal in &farm.animals {
        volumes.push(animal.volume());
    }
    volumes
}

pub fn numbers(farm: &Farm) -> u8 {
    if is_empty(farm) {
        return inner::one();
    }
    let counts = count(&farm.animals);
    let birds = match counts.get(&Bird(7)) {
        Some(birds) => *birds,
        None => 0,
    };
    sum(farm) * 50 + birds * 10 + two()
}
