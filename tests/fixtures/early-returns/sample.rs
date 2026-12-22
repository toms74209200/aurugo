pub struct Pair {
    pub first: u8,
    pub second: u8,
}

pub struct Holder {
    pub inside: Option<Option<u8>>,
}

pub fn less(a: u8, b: u8) -> Option<u8> {
    if a >= b { Some(a - b) } else { None }
}

pub fn digit(a: u8) -> Result<u8, String> {
    match a {
        0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 => Ok(a),
        10 => Err("".to_string()),
        _ => Err("too large".to_string()),
    }
}

pub fn in_let(a: u8, b: u8) -> Option<bool> {
    let c = less(a, b)?;
    let d: u8 = less(c, 1)?;
    Some(c == d + 1)
}

pub fn in_result(a: u8) -> Result<bool, String> {
    let b = digit(a)?;
    Ok(b % 2 == 0)
}

pub fn in_operands(a: u8, b: u8) -> Option<u8> {
    Some((a - 1) + less(a, b)? * 2)
}

pub fn in_arguments(a: u8, b: u8, c: u8) -> Option<u8> {
    less(a - 1, less(b, less(c, 1)?)?)
}

pub fn in_condition(a: u8, b: u8) -> Option<u8> {
    if less(a, b)? == 0 { less(b, 1) } else { Some(less(a, 1)?) }
}

pub fn in_subject(a: u8) -> Result<u8, String> {
    match digit(a)? {
        0 => digit(a + 10),
        1 => Ok(digit(a + 9)?),
        b => Ok(digit(b + 1)? * 10),
    }
}

pub fn after_and(a: u8, b: u8) -> Option<bool> {
    Some(a > 1 && less(a, b)? == 0)
}

pub fn after_or(a: u8, b: u8) -> Option<bool> {
    Some(a == 0 || less(a, b)? == 0 || less(a, 5)? > 1)
}

pub fn in_fields(a: u8, b: u8) -> Option<Pair> {
    Some(Pair {
        second: less(a, b)?,
        first: less(b - 1, a)?,
    })
}

pub fn first(a: Option<Pair>) -> Option<u8> {
    Some(a?.first)
}

pub fn twice(a: Option<Option<u8>>) -> Option<u8> {
    Some(a??)
}

pub fn once(a: Option<Option<u8>>) -> Option<u8> {
    a?
}

pub fn of_field(a: &Holder) -> Option<u8> {
    Some(a.inside?? + 1)
}

pub fn behind(a: &Option<u8>) -> Option<bool> {
    Some((*a)? == 1)
}

pub fn of_match(a: u8, b: Option<u8>) -> Option<u8> {
    let c = match a {
        0 => None,
        1 => b,
        _ => Some(a),
    }?;
    Some(match b {
        Some(d) => less(c, d)?,
        None => c,
    })
}

pub fn of_block(a: u8) -> Result<u8, u8> {
    let b = {
        let c = a / 2;
        if c > 2 { Ok(c) } else { Err(a) }
    }?;
    let d = if b == 3 { Err(b)? } else { b };
    Ok(d)
}

pub fn of_literals(a: bool) -> Option<Option<u8>> {
    let b = if a { Some(1)? } else { None? };
    Some(Some(b))
}

pub fn error_of_option(a: Result<u8, Option<bool>>) -> Result<bool, Option<bool>> {
    Ok(a? == 0)
}

pub fn text(a: Option<&'static str>) -> Option<usize> {
    let b = a?;
    Some(b.len() + a?.len())
}

pub fn nested(a: u8) -> Option<u8> {
    Some(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(less(a, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?, 0)?)
}
