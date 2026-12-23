pub enum Chain {
    End,
    Link(u8, &'static Chain),
}

pub fn length(chain: &Chain) -> u8 {
    match chain {
        Chain::End => 0,
        Chain::Link(_, rest) => length(rest) + 1,
    }
}

pub fn before(values: &[u8], index: usize) -> Option<u8> {
    let found = values.get(index)?;
    Some(found - 1)
}

pub fn checked(a: u8) -> Result<u8, String> {
    if a == 0 {
        return Err("zero".to_string());
    }
    Ok(a)
}
