pub fn without_value(a: u8, b: u8) -> u8 {
    let mut found = 0;
    if a == 0 {
        found = 1;
    } else if a == 1 {
        found = 2;
    } else if b == 2 {
        found = b - a;
    }
    found
}

pub fn result(a: u8, b: u8) -> u8 {
    if a == 0 {
        b
    } else if b / a > 3 {
        b / a
    } else if b < a {
        a - b
    } else {
        a + b
    }
}

pub fn values(a: u8, b: u8) -> u8 {
    let c = if a < b {
        1
    } else if a == b {
        2
    } else {
        3
    };
    c + result(
        if a == 5 {
            b
        } else if b == 5 {
            a
        } else {
            c
        },
        c,
    )
}

pub fn in_braces(a: u8, b: u8) -> u8 {
    if a > b {
        a - b
    } else {
        if a == b { 100 } else { b - a }
    }
}

pub fn more_than_an_if(a: u8, b: u8) -> u8 {
    let mut found = b;
    if a == 0 {
        found = 1;
    } else {
        let found_before = found;
        if b == 1 {
            found = found_before + 1;
        }
    }
    if a == 1 {
        found += 1;
    } else {
        if b == 2 {
            found += 2;
        }
        found += 3;
    }
    found
}

pub fn conditions_with_blocks(a: u8, b: u8) -> u8 {
    if a == 0 {
        0
    } else if {
        let quotient = b / a;
        quotient > 2
    } {
        1
    } else if b == 0 {
        2
    } else if {
        let quotient = a / b;
        quotient > 2
    } {
        3
    } else {
        4
    }
}

pub fn conditions_with_values(a: u8, b: u8) -> u8 {
    if a == 0 {
        0
    } else if (if b > 9 { b / a } else { 10 / a }) == 2 {
        1
    } else if b > 0
        && {
            let quotient = a / b;
            quotient == 2
        }
    {
        2
    } else if b == 0 || {
        let rest = a % b;
        rest == 1
    } {
        3
    } else {
        4
    }
}

pub fn conditions_in_order(a: u8, b: u8) -> u8 {
    let mut read = 0;
    let found = if {
        read += 1;
        a == 1
    } {
        10
    } else if {
        read += 2;
        b == 1
    } {
        20
    } else if {
        read += 4;
        a == b
    } {
        30
    } else {
        40
    };
    found + read
}

fn less(a: u8, b: u8) -> Option<u8> {
    if a < b { None } else { Some(a - b) }
}

pub fn conditions_that_return(a: u8, b: u8) -> Option<u8> {
    if a == 0 {
        Some(0)
    } else if less(a, b)? == 0 {
        Some(1)
    } else if b == 0 {
        Some(2)
    } else {
        less(b, 1)
    }
}

pub fn names(a: u8, b: u8) -> u8 {
    let c = a / 2;
    let d = if a == 0 {
        let c = b / 2;
        c
    } else if {
        let c = b / a;
        c == 1
    } {
        let value = c;
        value
    } else if c == 1 {
        let c = 7;
        c
    } else {
        let value = c / 3;
        value + c
    };
    c + d
}

pub fn after_match(a: Option<u8>, b: u8) -> u8 {
    match a {
        Some(c) => c / 2,
        None => {
            if b == 0 {
                1
            } else if b == 1 {
                2
            } else {
                b
            }
        }
    }
}

pub fn jumps(a: u8, b: u8) -> u8 {
    let mut sum = 0;
    for i in 0..a {
        if i == b {
            continue;
        } else if i > 9 {
            break;
        } else if sum > 30 {
            return sum;
        } else {
            sum += i;
        }
    }
    sum + 100
}
