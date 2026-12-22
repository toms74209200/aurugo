pub fn if_in_let(a: u8, inside: bool) -> u8 {
    let a = if inside { a } else { 2 };
    let unused = if inside { 1 } else { a };
    let b: u8 = { a };
    b
}

pub fn literals_in_branches(which: bool) -> i64 {
    let far = if which { 9_223_372_036_854_775_807 } else { -1 };
    let near = { if which { 1 } else { 2 } };
    far - near
}

pub fn literals_in_blocks(a: u8) -> u8 {
    ({ 200 } - { 100 }) + { { a } } / { 2 } + { 7u8 } % { 4 }
}

pub fn shadow_in_blocks(x: u8) -> u8 {
    let x = {
        let y = x / 2;
        let x = y == 3;
        if x { y } else { 1 }
    };
    let value = {
        let value = x * 2;
        value + 1
    };
    x + {
        let x = value;
        x * 10
    } + {
        let x = 1;
        x
    } + value
}

pub fn block_at_the_end(a: u8) -> u8 {
    let b = a / 2;
    {
        let a = b;
        {
            let b = a / 2;
            a + b
        }
    }
}

pub fn if_before_an_operator(a: i16, b: bool) -> i16 {
    let less = if b { a } else { 2 } - 1;
    let more = -if b { a } else { { 3 } } * 2;
    (if b { less } else { more } - more)
}

pub fn ladder_of_blocks(a: u8, b: u8) -> u8 {
    if {
        let half = a / 2;
        half == b
    } {
        1
    } else if if a > b { a == 3 } else { b == 3 } {
        2
    } else if {
        let sum = a / 2 + b / 2;
        sum > 100
    } && {
        let last = b % 10;
        last == 5
    } {
        3
    } else {
        4
    }
}

pub fn count_down(a: u8) -> u8 {
    if a == 0 {
        0
    } else {
        1 + {
            let less = a - 1;
            count_down(less)
        }
    }
}

fn add(stop: bool, value: u8) -> u8 {
    if stop { 255 - value + 1 + value } else { value }
}

fn sub(stop: bool, value: u8) -> u8 {
    if stop { value - value - 1 } else { value }
}

fn mul(stop: bool, value: u8) -> u8 {
    if stop { (255 - value / 2) * 2 } else { value }
}

fn is_neg(stop: bool, value: bool) -> bool {
    let lowest: i8 = if stop { -128 } else { 0 };
    let highest = -lowest;
    value
}

fn first_of(a: u8, b: u8, c: u8) -> u8 {
    if a > b { a } else { c }
}

pub fn order_of_operands(a: bool, b: bool, c: bool) -> u8 {
    add(a, 1)
        + {
            let two = sub(b, 2);
            two * 2
        }
        + mul(c, 3)
}

pub fn order_of_arguments(a: bool, b: bool, c: bool) -> u8 {
    first_of(add(a, 1), if sub(b, 1) == 1 { 2 } else { 3 }, mul(c, 3))
}

pub fn order_of_comparison(a: bool, b: bool, c: bool) -> bool {
    let equal = !is_neg(a, true) == {
        let two = sub(b, 2);
        two == 2
    };
    let less = mul(c, 3) < if equal { 1 } else { add(a, 4) };
    equal || less
}

pub fn order_of_calculations(a: u8, b: u8, c: u8) -> u8 {
    (a - b) * if b + c > 200 { 1 } else { c - a } + a * c
}

pub fn order_of_nested_blocks(a: bool, b: bool, c: bool) -> u8 {
    add(a, 1)
        + first_of(
            sub(b, 2),
            {
                let three = {
                    let two = mul(c, 2);
                    two + 1
                };
                three
            },
            add(b, 4),
        )
}

pub fn order_of_condition(a: bool, b: bool, c: bool) -> u8 {
    if is_neg(a, b) || {
        let two = sub(b, 2);
        two == mul(c, 2)
    } {
        add(c, 1)
    } else {
        sub(a, 2)
    }
}

pub fn skipped_by_and(a: bool, b: bool, c: bool) -> bool {
    a && {
        let two = sub(b, 2);
        two == 2
    } && is_neg(c, true)
}

pub fn skipped_by_or(a: bool, b: bool, c: bool) -> bool {
    let decided =
        a || {
            let two = sub(b, 2);
            two == 3
        } || is_neg(c, false);
    decided
}

pub fn skipped_in_operand(a: bool, b: bool, c: bool) -> bool {
    is_neg(b, a) == (a && (c || if is_neg(c, b) { sub(a, 1) == 1 } else { false }))
}
