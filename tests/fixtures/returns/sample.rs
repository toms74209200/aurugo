pub struct Pair {
    pub first: u8,
    pub second: u8,
}

pub fn at_least(a: u8, b: u8) {
    if b == 0 {
        return;
    }
    a - b;
}

pub fn early(a: u8) -> u8 {
    if a == 0 {
        return 1;
    }
    if a < 3 {
        return a + 250;
    } else if a == 3 {
        at_least(a, 5);
    }
    at_least(a, 4);
    a
}

pub fn first_of(a: Option<u8>, b: Option<u8>) -> Option<u8> {
    let c = match a {
        Some(c) => c,
        None => return b,
    };
    let d = match b {
        None => {
            at_least(c, 2);
            return None;
        }
        Some(0) => {
            return a;
        }
        Some(d) => d - 1,
    };
    Some(c - d)
}

pub fn in_an_operand(a: u8, b: u8) -> u8 {
    a - 1 + if b == 0 { return a } else { b } * 2
}

pub fn in_a_field(a: u8, b: Option<u8>) -> Pair {
    Pair {
        first: a - 1,
        second: match b {
            Some(second) => second,
            None => return Pair { first: 0, second: a },
        },
    }
}

pub fn of_branches(a: u8) -> u8 {
    return if a == 0 {
        7
    } else if a == 1 {
        return 8;
    } else {
        let b = a * 2;
        b
    };
}

pub fn on_every_way(a: Result<u8, bool>) -> u8 {
    match a {
        Ok(b) => {
            if b > 9 {
                return b / 9;
            }
            return b;
        }
        Err(true) => return 1,
        Err(false) => {}
    }
    2
}

pub fn of_a_call(a: u8) {
    if a > 3 {
        return at_least(a, 5);
    }
    at_least(a, 2);
}

pub fn before_other_code(a: u8, b: u8) -> u8 {
    let c = a + 1;
    let d = b;
    {
        return c;
    }
    at_least(c, d);
    d
}
