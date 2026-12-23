pub struct Pair {
    pub first: u8,
    pub second: u8,
}

pub fn half(a: u8) -> Option<u8> {
    if a % 2 == 0 { Some(a / 2) } else { None }
}

pub fn break_before_return(a: u8, b: u8) -> u8 {
    loop { break { if a > 1 { break b; } return 3 } }
}

pub fn break_before_value(a: u8, b: u8) -> u8 {
    let c = loop { break { if a > 1 { break 1; } b } };
    c / 2 + b / 4
}

pub fn break_of_the_outer_loop(a: u8, b: u8) -> u8 {
    'outer: loop {
        let c = loop {
            break {
                if a == 1 { break 'outer 7; }
                if a == 2 { break 8; }
                if a == 3 { break 'outer 9; }
                b
            }
        };
        break 'outer { if c == b { break 'outer c / 2; } c / 4 };
    }
}

pub fn break_in_a_match(a: u8, b: u8) -> u8 {
    let mut turns = 0;
    let c = loop {
        turns += 1;
        break match a % 4 {
            0 => { if b > 9 { break turns; } b }
            1 => break loop { break { if b == 1 { break 4; } 5 } },
            2 => { if turns < 3 { continue; } return turns }
            _ => match half(b) { Some(d) => { break d } None => 6 },
        };
    };
    c / 2 + turns
}

pub fn break_without_value(a: u8, mut b: u8) -> u8 {
    loop {
        if b >= 200 { break; }
        b += 1;
        break { if a > b { break; } b /= 2; if b > 3 { continue; } };
    }
    b
}

pub fn return_in_return(a: u8, b: u8) -> u8 {
    return { if a > b { return a / 2; } return { if a == b { return 9; } b } };
}

pub fn return_in_break(a: u8, b: u8) -> Option<u8> {
    loop { break { if a > b { return half(a); } if a == b { break half(half(b)?); } Some(1) } }
}

pub fn break_in_a_condition(a: u8, mut b: u8) -> u8 {
    'turns: while { if b > a { break 'turns; } b += 1; if b % 5 == 0 { continue 'turns; } b < 90 } {
        b += 2;
    }
    b
}

pub fn break_in_bounds(a: u8, b: u8) -> u8 {
    let mut c = 0;
    loop {
        c += 1;
        for i in { if a == 1 { break; } 1 }..({ if b == c { break; } 3 }) {
            for j in i..=({ if i == a { break; } if c == 9 { return i; } i }) {
                c += j;
            }
        }
        if c > 100 { break; }
    }
    c
}

pub fn assignment_in_assignment(a: u8, b: u8) -> u8 {
    let mut c = 1;
    let mut d = 2;
    c = { d = { c = a / 2; c / 2 }; c / 2 + d };
    d += { c += { d = b / 4; d / 2 }; d /= 2; c / 4 };
    c / 2 + d / 2
}

pub fn assignment_of_a_loop(mut a: u8, b: u8) -> u8 {
    a = loop { a /= 2; break { if a > b { break a / 2; } a = 3; a + b / 2 } };
    a
}

pub fn assignment_to_a_field(a: u8, b: u8) -> u8 {
    let mut pair = Pair { first: a, second: b };
    pair.first = { pair = Pair { first: b / 2, second: a / 2 }; pair.second = pair.first / 2; pair.second };
    pair.second += loop { break { if a > b { break pair.first / 2; } pair.first = 1; pair.second / 2 } };
    pair.first / 2 + pair.second / 2
}

pub fn operands_around_jumps(mut a: u8, b: u8) -> u8 {
    a / 2 + loop { break { if b > 9 { a = 1; break a; } a /= 4; a } } + a / 4
}
