pub fn grouped_as_written(a: i32, b: i32, c: i32) -> i32 {
    a - (b - c) * (a + b) / (c % (b * a))
}

pub fn grouped_by_precedence(a: i32, b: i32, c: i32) -> i32 {
    a - b - c * a / b % c + a
}

pub fn minus_before_product(a: i16, b: i16) -> i16 {
    -a * b - -b % -a
}

pub fn minus_of_minus(a: i8) -> i8 {
    -(-a)
}

pub fn compared(a: u8, b: u8) -> bool {
    a - b == b / 2 && a % 10 + 1 < b * 2
}

pub fn literals_of_the_other_type(a: u64) -> bool {
    18_446_744_073_709_551_615 - a > 0xFF * a
}

pub fn literal_typed_later(a: i64) -> i64 {
    let step = 2 + 3 * 4;
    a * step
}

pub fn divided_by_literals(a: i8) -> i8 {
    a / 2 % 10 - a / -2 - a % -3 / 1
}

pub fn half_of_half(a: i8) -> i8 {
    half(half(a) / 2)
}

fn half(a: i8) -> i8 {
    a / 2
}

pub fn quotient_of_minus_one(a: i8) -> i8 {
    a / -1
}

pub fn remainder_of_minus_one(a: i8) -> i8 {
    a % -1
}

pub fn literals_only(which: u8) -> i8 {
    if which == 0 {
        100 + 27
    } else if which == 1 {
        -128 / 2
    } else if which == 2 {
        -7 % 4 - 7 / -2
    } else if which == 3 {
        -128i8 + 0
    } else {
        -0
    }
}

pub fn overflow_of_literals(which: u8) -> u8 {
    if which == 0 {
        200u8 + 100u8
    } else if which == 1 {
        1 - 2
    } else if which == 2 {
        16 * 16
    } else if which == 3 {
        1 / 0
    } else if which == 4 {
        1 % 0
    } else if which == 5 {
        which / 0
    } else if which == 6 {
        which % 0
    } else {
        which
    }
}

pub fn overflow_of_signed_literals(which: u8) -> i8 {
    if which == 0 {
        -(-128)
    } else if which == 1 {
        -128 / -1
    } else if which == 2 {
        -128 % -1
    } else if which == 3 {
        -128 - 1
    } else {
        -(-127)
    }
}

pub fn guarded(a: i32, b: i32) -> bool {
    b != 0 && a / b > 1 || b == 0 && a == 0
}

pub fn unused_overflow(a: u8) -> u8 {
    let unused = a + 1;
    a
}

pub fn overflow_in_an_argument(a: u8) -> u8 {
    first(a, a + 1)
}

fn first(a: u8, b: u8) -> u8 {
    a
}

pub fn overflow_before_division(a: u8, b: u8) -> u8 {
    (a + b) / 2
}

pub fn factorial(n: u32) -> u32 {
    if n == 0 { 1 } else { n * factorial(n - 1) }
}

pub fn greatest_common_divisor(a: usize, b: usize) -> usize {
    if b == 0 {
        a
    } else {
        greatest_common_divisor(b, a % b)
    }
}

pub fn named_as_helpers(add: i8, sub: i8, mul: i8, div: i8, rem: i8, neg: i8, integer: i8) -> i8 {
    let panic = add - sub;
    -neg + panic * mul / div % rem + integer
}
