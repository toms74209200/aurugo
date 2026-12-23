pub fn nothing() {}

pub fn at_least(a: u8, b: u8) {
    a - b;
}

pub fn with_end(a: u8) {
    at_least(a, 1);
    at_least(a, 2)
}

pub fn half(a: u8) -> Option<u8> {
    if a % 2 == 0 { Some(a / 2) } else { None }
}

pub fn both(a: u8, b: u8) -> Option<u8> {
    half(a)?;
    half(half(b)?)?;
    Some(a - b)
}

fn too_large() -> Result<bool, String> {
    Err("large".to_string())
}

pub fn first_error(a: Result<u8, String>, b: Result<bool, String>) -> Result<u8, String> {
    b?;
    let c = a?;
    if c > 100 {
        too_large()?;
    }
    Ok(c)
}

pub fn without_else(a: u8) -> u8 {
    if a > 4 {
        at_least(a, 10);
    }
    a + 1
}

pub fn chosen(a: u8) -> u8 {
    if a == 0 {
        at_least(a, 0)
    } else if a < 5 {
        let b = a * 2;
        at_least(b, 5);
    } else {
        half(a);
    }
    match a {
        7 => at_least(a, 8),
        8 => {}
        b => {
            let c = b + 250;
            at_least(c, b)
        }
    }
    a
}

pub fn scopes(a: u8) -> u8 {
    let b = a;
    {
        let b = b + 100;
        at_least(b, 101);
    }
    {
        at_least(b, 0);
    };
    b
}

pub fn unused(a: u8, b: String) -> u8 {
    a;
    5u8;
    "text";
    a * 3;
    half(a) == None;
    if a == 1 { half(a) } else { Some(a - 2) };
    { let c = a; c - 1 };
    b;
    a
}

pub fn options(a: Option<Option<u8>>) -> bool {
    match a {
        Some(Some(b)) => at_least(b, 3),
        Some(None) => {}
        None => nothing(),
    }
    true
}
