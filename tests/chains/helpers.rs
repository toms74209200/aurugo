use crate::world::Value;

pub type Next = Box<dyn FnMut() -> Option<Value>>;

pub const MIRRORED: [(&str, u64); 26] = [
    ("Option", 0xd0dc_994b_4d44_7db7),
    ("Iterator", 0x9df7_23f3_2257_bf08),
    ("Tuple2", 0x3941_781a_3c5e_d9d0),
    ("mapIter", 0x2b16_f58e_5546_8320),
    ("foldIter", 0x8fcf_96c9_dba2_9d70),
    ("iterSlice", 0xca33_789a_6fb4_2c35),
    ("iterOption", 0x0900_0deb_1436_d64a),
    ("inspectIter", 0x77ae_0414_7705_1671),
    ("filterIter", 0xbefb_d56a_39bc_3c54),
    ("filterMapIter", 0x8101_8d46_0faf_8aba),
    ("mapWhileIter", 0x7dc3_d05a_3cdd_ff64),
    ("skipWhileIter", 0xe6f5_69cb_6088_9904),
    ("takeWhileIter", 0xc0e6_3fe7_c84c_101e),
    ("enumerateIter", 0xbf6b_e4c9_dcd6_3825),
    ("zipIter", 0x4fc0_5cc4_abbb_7ba4),
    ("chainIter", 0x40ea_5c13_40bc_b029),
    ("skipIter", 0xc45a_07d8_9120_49c9),
    ("takeIter", 0x90f0_4ab0_bd01_ad25),
    ("flattenIter", 0x93bd_e563_27d8_42c6),
    ("fuseIter", 0x0bf8_fc11_d021_5042),
    ("valuesOf", 0x4d0a_69d6_2b24_2404),
    ("countIter", 0xe559_f0fc_69df_21b8),
    ("lastIter", 0x2250_4fe5_17ed_b220),
    ("nthIter", 0xc3e2_6e20_3339_ad3e),
    ("anyIter", 0x34af_19fd_4ce8_7a56),
    ("maxByKeyIter", 0xa605_092c_c600_a717),
];

pub fn fingerprint(go: &str) -> u64 {
    let bytes = go.bytes();
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
    })
}

pub fn iter_slice(values: Vec<Value>) -> Next {
    let mut rest = values.into_iter();
    Box::new(move || rest.next())
}

pub fn iter_option(option: Option<Value>) -> Next {
    let mut rest = option;
    Box::new(move || rest.take())
}

pub fn inspect_iter(mut source: Next, look: impl Fn(Value) + 'static) -> Next {
    Box::new(move || {
        let next = source()?;
        look(next);
        Some(next)
    })
}

pub fn filter_iter(mut source: Next, holds: impl Fn(Value) -> bool + 'static) -> Next {
    Box::new(move || {
        loop {
            let next = source()?;
            if holds(next) {
                return Some(next);
            }
        }
    })
}

pub fn filter_map_iter(
    mut source: Next,
    change: impl Fn(Value) -> Option<Value> + 'static,
) -> Next {
    Box::new(move || {
        loop {
            if let changed @ Some(_) = change(source()?) {
                return changed;
            }
        }
    })
}

pub fn map_while_iter(mut source: Next, change: impl Fn(Value) -> Option<Value> + 'static) -> Next {
    Box::new(move || change(source()?))
}

pub fn skip_while_iter(mut source: Next, holds: impl Fn(Value) -> bool + 'static) -> Next {
    let mut started = false;
    Box::new(move || {
        loop {
            let next = source()?;
            if started || !holds(next) {
                started = true;
                return Some(next);
            }
        }
    })
}

pub fn take_while_iter(mut source: Next, holds: impl Fn(Value) -> bool + 'static) -> Next {
    let mut ended = false;
    Box::new(move || {
        if ended {
            return None;
        }
        let next = source()?;
        ended = !holds(next);
        (!ended).then_some(next)
    })
}

pub fn enumerate_iter(mut source: Next, pair: fn(Value, Value) -> Value) -> Next {
    let mut number = 0;
    Box::new(move || {
        let next = source()?;
        number += 1;
        Some(pair(number - 1, next))
    })
}

pub fn zip_iter(mut left: Next, mut right: Next, pair: fn(Value, Value) -> Value) -> Next {
    Box::new(move || {
        let left = left()?;
        Some(pair(left, right()?))
    })
}

pub fn chain_iter(first: Next, mut second: Next) -> Next {
    let mut first = Some(first);
    Box::new(move || {
        if let Some(asked) = &mut first {
            if let next @ Some(_) = asked() {
                return next;
            }
            first = None;
        }
        second()
    })
}

pub fn skip_iter(mut source: Next, count: usize) -> Next {
    let mut count = count;
    Box::new(move || {
        while count > 0 {
            source()?;
            count -= 1;
        }
        source()
    })
}

pub fn take_iter(mut source: Next, count: usize) -> Next {
    let mut count = count;
    Box::new(move || {
        count = count.checked_sub(1)?;
        source()
    })
}

pub fn flatten_iter(mut source: Next, change: impl Fn(Value) -> Next + 'static) -> Next {
    let mut current: Option<Next> = None;
    Box::new(move || {
        loop {
            if let Some(asked) = &mut current {
                if let next @ Some(_) = asked() {
                    return next;
                }
                current = None;
            }
            current = Some(change(source()?));
        }
    })
}

pub fn fuse_iter(source: Next) -> Next {
    let mut source = Some(source);
    Box::new(move || {
        let next = source.as_mut()?();
        if next.is_none() {
            source = None;
        }
        next
    })
}

pub fn values_of(it: &mut Next, mut each: impl FnMut(Value)) {
    while let Some(next) = it() {
        each(next);
    }
}

pub fn count_iter(it: &mut Next) -> usize {
    let mut count = 0;
    while it().is_some() {
        count += 1;
    }
    count
}

pub fn last_iter(it: &mut Next) -> Option<Value> {
    let mut last = None;
    while let next @ Some(_) = it() {
        last = next;
    }
    last
}

pub fn nth_iter(it: &mut Next, n: usize) -> Option<Value> {
    for _ in 0..n {
        it()?;
    }
    it()
}

pub fn any_iter(it: &mut Next, holds: impl Fn(Value) -> bool) -> bool {
    while let Some(next) = it() {
        if holds(next) {
            return true;
        }
    }
    false
}

pub fn max_by_key_iter(it: &mut Next, key_of: impl Fn(Value) -> bool) -> Option<Value> {
    let mut largest = it()?;
    let mut highest = key_of(largest);
    while let Some(next) = it() {
        let key = key_of(next);
        if key >= highest {
            (largest, highest) = (next, key);
        }
    }
    Some(largest)
}
