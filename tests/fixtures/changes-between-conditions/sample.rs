use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Value(u8),
    Text(String),
    Nothing,
}

struct Holder {
    event: Event,
}

pub fn answers_of_sets() {
    let mut set = HashSet::new();
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(9);
        1u8
    };
    if set.insert(next()) && let Event::Value(value) = event {
        println!("inserted {value}");
    } else {
        println!("not inserted");
    }

    let mut event = Some(Event::Nothing);
    let mut next = || {
        event = Some(Event::Value(8));
        1u8
    };
    if set.remove(&next()) && let Some(Event::Value(value)) = event {
        println!("removed {value}");
    } else {
        println!("not removed");
    }

    let mut event = Event::Value(1);
    let mut next = || {
        event = Event::Nothing;
        2u8
    };
    if !set.remove(&next()) && let Event::Value(value) = event {
        println!("missing {value}");
    } else {
        println!("nothing");
    }
}

pub fn answers_of_vectors() {
    let mut answers = vec![true, false, true];
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(9);
        0usize
    };
    if answers.remove(next()) && let Event::Value(value) = event {
        println!("removed {value}");
    } else {
        println!("not removed");
    }

    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Text("last".to_string());
        1usize
    };
    if answers.swap_remove(next()) && let Event::Text(text) = &event {
        println!("swapped {text}");
    } else {
        println!("not swapped");
    }
}

pub fn calls() {
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(7);
        true
    };
    if next() && let Event::Value(value) = event {
        println!("called {value}");
    } else {
        println!("not called");
    }
}

pub fn comparisons() {
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(6);
        1u8
    };
    if next() == 1 && let Event::Value(value) = event {
        println!("equal {value}");
    } else {
        println!("not equal");
    }
}

pub fn closures_of_iterators() {
    let numbers = vec![1, 2, 3];
    let mut event = Event::Nothing;
    let is_found = |number: &u8| *number == 2;
    if numbers.iter().any(|number| {
        event = Event::Value(*number);
        is_found(number)
    }) && let Event::Value(value) = event
    {
        println!("found {value}");
    } else {
        println!("not found");
    }
}

pub fn later_conditions() {
    let mut set = HashSet::new();
    let (mut event, mut option) = (Event::Nothing, None);
    let mut next = || {
        event = Event::Value(5);
        option = Some(4u8);
        1u8
    };
    if set.insert(next())
        && let Some(number) = option
        && number == 4
        && let Event::Value(value) = event
    {
        println!("both {number} {value}");
    } else {
        println!("not both");
    }
}

pub fn turns() {
    let mut set = HashSet::new();
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(3);
        100u8
    };
    while set.insert(next()) && let Event::Value(value) = &event {
        println!("turn {value}");
        break;
    }
}

pub fn branches() {
    let mut set = HashSet::new();
    let mut event = Event::Nothing;
    let mut next = || {
        event = Event::Value(2);
        1u8
    };
    if set.contains(&1) {
        println!("first");
    } else if set.insert(next()) && let Event::Value(value) = event {
        println!("second {value}");
    } else {
        println!("third");
    }
}

pub fn parts() {
    let mut set = HashSet::new();
    let mut holder = Holder { event: Event::Nothing };
    let mut next = || {
        holder.event = Event::Value(1);
        1u8
    };
    if set.insert(next()) && let Event::Value(value) = &holder.event {
        println!("field {value}");
    } else {
        println!("no field");
    }
}
