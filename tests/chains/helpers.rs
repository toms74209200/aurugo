use crate::world::Value;

pub trait Iterate {
    fn next(&mut self) -> Option<Value>;

    fn next_back(&mut self) -> Option<Value>;
}

pub type Next = Box<dyn Iterate>;

impl<F: FnMut() -> Option<Value>> Iterate for F {
    fn next(&mut self) -> Option<Value> {
        self()
    }

    fn next_back(&mut self) -> Option<Value> {
        panic!("Go has no `NextBack` for this iterator");
    }
}

pub const MIRRORED: [(&str, u64); 36] = [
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
    ("revIter", 0x321a_81f5_cecc_bb2d),
    ("nextBack", 0xbc22_057d_9830_c086),
    ("nextBackOfSliceIter", 0x390b_e8db_fe54_9b97),
    ("nextBackOfOptionIter", 0x0311_279f_f639_1786),
    ("nextBackOfMappedIter", 0x3a53_93c3_7f85_b1b0),
    ("nextBackOfInspectedIter", 0xe951_439f_b39c_8707),
    ("nextBackOfFilteredIter", 0x9af0_d4eb_e334_57ad),
    ("nextBackOfFilterMappedIter", 0xba63_33c2_641b_d6e5),
    ("nextBackOfChainedIter", 0x2ea9_523e_8be2_27e2),
    ("nextBackOfFlattenedIter", 0x9881_a922_41fb_a125),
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

struct SliceIter {
    rest: std::vec::IntoIter<Value>,
}

impl Iterate for SliceIter {
    fn next(&mut self) -> Option<Value> {
        self.rest.next()
    }

    fn next_back(&mut self) -> Option<Value> {
        self.rest.next_back()
    }
}

pub fn iter_slice(values: Vec<Value>) -> Next {
    let rest = values.into_iter();
    Box::new(SliceIter { rest })
}

struct OptionIter {
    rest: Option<Value>,
}

impl Iterate for OptionIter {
    fn next(&mut self) -> Option<Value> {
        self.rest.take()
    }

    fn next_back(&mut self) -> Option<Value> {
        self.next()
    }
}

pub fn iter_option(option: Option<Value>) -> Next {
    Box::new(OptionIter { rest: option })
}

struct InspectedIter<F> {
    source: Next,
    look: F,
}

impl<F: Fn(Value)> Iterate for InspectedIter<F> {
    fn next(&mut self) -> Option<Value> {
        let next = self.source.next()?;
        (self.look)(next);
        Some(next)
    }

    fn next_back(&mut self) -> Option<Value> {
        let last = self.source.next_back()?;
        (self.look)(last);
        Some(last)
    }
}

pub fn inspect_iter(source: Next, look: impl Fn(Value) + 'static) -> Next {
    Box::new(InspectedIter { source, look })
}

struct FilteredIter<F> {
    source: Next,
    holds: F,
}

impl<F: Fn(Value) -> bool> Iterate for FilteredIter<F> {
    fn next(&mut self) -> Option<Value> {
        loop {
            let next = self.source.next()?;
            if (self.holds)(next) {
                return Some(next);
            }
        }
    }

    fn next_back(&mut self) -> Option<Value> {
        loop {
            let last = self.source.next_back()?;
            if (self.holds)(last) {
                return Some(last);
            }
        }
    }
}

pub fn filter_iter(source: Next, holds: impl Fn(Value) -> bool + 'static) -> Next {
    Box::new(FilteredIter { source, holds })
}

struct FilterMappedIter<F> {
    source: Next,
    change: F,
}

impl<F: Fn(Value) -> Option<Value>> Iterate for FilterMappedIter<F> {
    fn next(&mut self) -> Option<Value> {
        loop {
            if let changed @ Some(_) = (self.change)(self.source.next()?) {
                return changed;
            }
        }
    }

    fn next_back(&mut self) -> Option<Value> {
        loop {
            if let changed @ Some(_) = (self.change)(self.source.next_back()?) {
                return changed;
            }
        }
    }
}

pub fn filter_map_iter(source: Next, change: impl Fn(Value) -> Option<Value> + 'static) -> Next {
    Box::new(FilterMappedIter { source, change })
}

pub fn map_while_iter(mut source: Next, change: impl Fn(Value) -> Option<Value> + 'static) -> Next {
    Box::new(move || change(source.next()?))
}

pub fn skip_while_iter(mut source: Next, holds: impl Fn(Value) -> bool + 'static) -> Next {
    let mut started = false;
    Box::new(move || {
        loop {
            let next = source.next()?;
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
        let next = source.next()?;
        ended = !holds(next);
        (!ended).then_some(next)
    })
}

pub fn enumerate_iter(mut source: Next, pair: fn(Value, Value) -> Value) -> Next {
    let mut number = 0;
    Box::new(move || {
        let next = source.next()?;
        number += 1;
        Some(pair(number - 1, next))
    })
}

pub fn zip_iter(mut left: Next, mut right: Next, pair: fn(Value, Value) -> Value) -> Next {
    Box::new(move || {
        let left = left.next()?;
        Some(pair(left, right.next()?))
    })
}

struct ChainedIter {
    first: Option<Next>,
    second: Next,
}

impl Iterate for ChainedIter {
    fn next(&mut self) -> Option<Value> {
        if let Some(first) = &mut self.first {
            if let next @ Some(_) = first.next() {
                return next;
            }
            self.first = None;
        }
        self.second.next()
    }

    fn next_back(&mut self) -> Option<Value> {
        let last = self.second.next_back();
        last.or_else(|| self.first.as_mut()?.next_back())
    }
}

pub fn chain_iter(first: Next, second: Next) -> Next {
    let first = Some(first);
    Box::new(ChainedIter { first, second })
}

pub fn skip_iter(mut source: Next, count: usize) -> Next {
    let mut count = count;
    Box::new(move || {
        while count > 0 {
            source.next()?;
            count -= 1;
        }
        source.next()
    })
}

pub fn take_iter(mut source: Next, count: usize) -> Next {
    let mut count = count;
    Box::new(move || {
        count = count.checked_sub(1)?;
        source.next()
    })
}

struct FlattenedIter<F> {
    source: Next,
    change: F,
    current: Option<Next>,
    last: Option<Next>,
}

impl<F: Fn(Value) -> Next> Iterate for FlattenedIter<F> {
    fn next(&mut self) -> Option<Value> {
        loop {
            if let Some(asked) = &mut self.current {
                if let next @ Some(_) = asked.next() {
                    return next;
                }
                self.current = None;
            }
            let following = self.source.next().map(&self.change);
            self.current = Some(following.or_else(|| self.last.take())?);
        }
    }

    fn next_back(&mut self) -> Option<Value> {
        loop {
            if let Some(asked) = &mut self.last {
                if let last @ Some(_) = asked.next_back() {
                    return last;
                }
                self.last = None;
            }
            match self.source.next_back() {
                Some(previous) => self.last = Some((self.change)(previous)),
                None => return self.current.as_mut()?.next_back(),
            }
        }
    }
}

pub fn flatten_iter(source: Next, change: impl Fn(Value) -> Next + 'static) -> Next {
    Box::new(FlattenedIter {
        source,
        change,
        current: None,
        last: None,
    })
}

struct ReversedIter {
    source: Next,
}

impl Iterate for ReversedIter {
    fn next(&mut self) -> Option<Value> {
        self.source.next_back()
    }

    fn next_back(&mut self) -> Option<Value> {
        self.source.next()
    }
}

pub fn rev_iter(source: Next) -> Next {
    Box::new(ReversedIter { source })
}

pub fn fuse_iter(source: Next) -> Next {
    let mut source = Some(source);
    Box::new(move || {
        let next = source.as_mut()?.next();
        if next.is_none() {
            source = None;
        }
        next
    })
}

pub fn values_of(it: &mut Next, mut each: impl FnMut(Value)) {
    while let Some(next) = it.next() {
        each(next);
    }
}

pub fn count_iter(it: &mut Next) -> usize {
    let mut count = 0;
    while it.next().is_some() {
        count += 1;
    }
    count
}

pub fn last_iter(it: &mut Next) -> Option<Value> {
    let mut last = None;
    while let next @ Some(_) = it.next() {
        last = next;
    }
    last
}

pub fn nth_iter(it: &mut Next, n: usize) -> Option<Value> {
    for _ in 0..n {
        it.next()?;
    }
    it.next()
}

pub fn any_iter(it: &mut Next, holds: impl Fn(Value) -> bool) -> bool {
    while let Some(next) = it.next() {
        if holds(next) {
            return true;
        }
    }
    false
}

pub fn max_by_key_iter(it: &mut Next, key_of: impl Fn(Value) -> bool) -> Option<Value> {
    let mut largest = it.next()?;
    let mut highest = key_of(largest);
    while let Some(next) = it.next() {
        let key = key_of(next);
        if key >= highest {
            (largest, highest) = (next, key);
        }
    }
    Some(largest)
}
