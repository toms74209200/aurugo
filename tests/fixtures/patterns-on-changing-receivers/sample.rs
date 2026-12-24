#[derive(Clone, PartialEq)]
enum Task {
    Waiting(u8),
    Running { name: String, turns: Option<u8> },
    Done,
}
fn turns_of(task: &Task) -> u8 {
    match task {
        Task::Waiting(turns) => *turns,
        Task::Running { name, turns } => name.len() as u8 * 10 + turns.unwrap_or(9),
        Task::Done => 100,
    }
}
impl Task {
    fn step(&mut self) -> bool {
        match self {
            Task::Waiting(turns) if *turns > 1 => {
                let left = *turns - 1;
                *self = Task::Waiting(left);
            }
            Task::Waiting(turns) => {
                let turns = Some(*turns);
                *self = Task::Running {
                    name: "ab".to_string(),
                    turns,
                };
            }
            Task::Running { turns: None, .. } => *self = Task::Done,
            Task::Running { name, .. } => {
                let name = name.clone();
                *self = Task::Running { name, turns: None };
            }
            Task::Done => return false,
        }
        true
    }
    fn first(&mut self) -> u8 {
        if let Task::Waiting(turns) = self {
            return *turns;
        }
        0
    }
    fn second(&mut self) -> u8 {
        let Task::Waiting(turns) = self else {
            return 9;
        };
        *turns
    }
    fn first_in_a_closure(&mut self) -> u8 {
        let mut first = || {
            if let Task::Waiting(turns) = self {
                return *turns;
            }
            0
        };
        first() + first()
    }
    fn second_in_a_closure(&mut self) -> u8 {
        let mut second = || {
            let Task::Waiting(turns) = self else {
                *self = Task::Waiting(4);
                return 9;
            };
            *turns
        };
        second() * 10 + second()
    }
    fn ladder(&mut self, is_known: bool) -> u8 {
        if is_known {
            1
        } else if let Task::Waiting(turns) = self {
            *turns
        } else if let Task::Running { turns, .. } = self {
            turns.unwrap_or(7)
        } else {
            3
        }
    }
    fn chain(&mut self, least: u8) -> u8 {
        if least > 0
            && let Task::Running { name, turns } = self
            && let Some(turns) = turns
            && *turns >= least
        {
            *turns + name.len() as u8
        } else {
            0
        }
    }
    fn chain_with_a_change(&mut self) -> bool {
        if let Task::Waiting(_) = self
            && self.step()
            && let Task::Running { .. } = self
        {
            true
        } else {
            false
        }
    }
    fn until_done(&mut self) -> u8 {
        let mut sum = 0;
        while let Task::Waiting(turns)
        | Task::Running {
            turns: Some(turns), ..
        } = self
        {
            sum += *turns;
            self.step();
        }
        while let Task::Running { .. } = self
            && self.step()
        {
            sum += 50;
        }
        sum
    }
    fn until_replaced(&mut self) -> u8 {
        let mut sum = 0;
        let mut next = || {
            while let Task::Waiting(turns) = self {
                sum += *turns;
                *self = match *turns {
                    0 => Task::Done,
                    turns => Task::Waiting(turns - 1),
                };
            }
        };
        next();
        next();
        sum
    }
    fn matches(&mut self) -> u8 {
        let is_short = matches!(self, Task::Waiting(turns) if *turns < 2);
        let mut is_over = || matches!(self, Task::Done | Task::Running { turns: None, .. });
        match (is_short, is_over()) {
            (true, _) => 1,
            (_, true) => 2,
            _ => 3,
        }
    }
    fn arms(&mut self) -> usize {
        match self {
            Task::Waiting(turns) if *turns > 2 => 1,
            Task::Waiting(1) => 2,
            Task::Waiting(turns) => *turns as usize + 10,
            Task::Running { name, turns: None } => name.len() + 20,
            _ => 3,
        }
    }
    fn dereferenced(&mut self) -> u8 {
        let mut sum = 0;
        while let Task::Waiting(turns) = *self {
            sum += turns;
            *self = Task::Done;
        }
        if let Task::Done = *self {
            sum += 20;
        }
        let Task::Done = *self else {
            return match *self {
                Task::Running {
                    turns: Some(turns), ..
                } if turns > 0 => turns,
                _ => 40,
            };
        };
        if matches!(*self, Task::Waiting(turns) if turns > 0) {
            sum
        } else {
            sum + 1
        }
    }
    fn borrowed(&mut self) -> usize {
        let Task::Running { name, .. } = &*self else {
            if let (Task::Waiting(turns), 1) = (&*self, 1) {
                return *turns as usize;
            }
            return 30;
        };
        let size = name.len();
        match &*self {
            Task::Running { turns, .. } if turns.is_some() => size + 1,
            _ => size,
        }
    }
    fn passed(&mut self) -> u8 {
        let before = turns_of(self);
        if let Task::Waiting(turns) = self {
            let turns = *turns;
            self.step();
            if let Task::Waiting(left) = self {
                return *left * 10 + turns;
            }
        }
        before + turns_of(self)
    }
    fn replaced(&mut self) -> u8 {
        if let Task::Running { name, .. } = self {
            let name = name.clone();
            *self = Task::Waiting(name.len() as u8);
        }
        if let Task::Waiting(turns) = self {
            *turns
        } else {
            0
        }
    }
}
#[derive(Clone)]
enum Slot<T> {
    Empty,
    Full(T),
}
impl<T: Clone> Slot<T> {
    fn take(&mut self) -> Option<T> {
        let Slot::Full(value) = self else {
            return None;
        };
        let value = value.clone();
        *self = Slot::Empty;
        Some(value)
    }
}
trait Turn {
    fn turn(&mut self) -> u8;
}
enum Light {
    Red(u8),
    Green,
}
impl Turn for Light {
    fn turn(&mut self) -> u8 {
        if let Light::Red(left) = self {
            let left = *left;
            *self = Light::Green;
            left
        } else {
            *self = Light::Red(5);
            0
        }
    }
}
struct Desk {
    light: Light,
    turns: u8,
}
impl Desk {
    fn turn(&mut self) -> u8 {
        if let Light::Red(left) = &self.light {
            self.turns += *left;
        }
        let light = self.light.turn();
        if let Desk {
            light: Light::Red(left),
            turns,
        } = self
        {
            light + *left + *turns
        } else {
            light
        }
    }
}
pub fn run() {
    let mut start = Task::Waiting(3);
    loop {
        println!("{}", turns_of(&start));
        let mut task = start.clone();
        println!("{} {}", task.first(), task.second());
        println!("{} {}", task.first_in_a_closure(), task.chain(1));
        println!("{} {}", task.ladder(true), task.ladder(false));
        println!("{} {}", task.matches(), task.arms());
        println!("{}", task.borrowed());
        println!("{} {}", task.passed(), turns_of(&task));
        println!("{} {}", task.chain_with_a_change(), turns_of(&task));
        println!("{} {}", task.replaced(), turns_of(&task));
        println!("{} {}", task.second_in_a_closure(), turns_of(&task));
        task = start.clone();
        println!("{} {}", task.second_in_a_closure(), turns_of(&task));
        task = start.clone();
        println!("{} {}", task.until_done(), turns_of(&task));
        task = start.clone();
        println!("{} {}", task.until_replaced(), turns_of(&task));
        task = start.clone();
        println!("{} {}", task.dereferenced(), turns_of(&task));
        if !start.step() {
            break;
        }
    }
    let mut slot = Slot::Full("a".to_string());
    println!("{}", slot.take().unwrap_or("b".to_string()));
    println!("{}", slot.take().unwrap_or("b".to_string()));
    let mut desk = Desk {
        light: Light::Green,
        turns: 0,
    };
    println!("{} {} {}", desk.turn(), desk.turn(), desk.turn());
}
