use crate::world::Value;

pub trait Iterate {
    fn next(&mut self) -> Option<Value>;

    fn next_back(&mut self) -> Option<Value>;

    fn len(&self) -> usize {
        panic!("Go has no `Len` for this iterator");
    }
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

pub const MIRRORED: [(&str, u64); 76] = [
    ("Option", 0xd0dc_994b_4d44_7db7),
    ("Iterator", 0x9df7_23f3_2257_bf08),
    ("Tuple2", 0x3941_781a_3c5e_d9d0),
    ("integer", 0xa60c_022c_4827_0bc0),
    ("mapIter", 0x2b16_f58e_5546_8320),
    ("foldIter", 0x8fcf_96c9_dba2_9d70),
    ("iterSlice", 0xca33_789a_6fb4_2c35),
    ("iterRange", 0x3e53_61e6_b53c_23d9),
    ("iterInclusive", 0x4885_5fc7_7ae5_b055),
    ("iterInclusiveBy", 0x338d_e2ad_74a0_d794),
    ("lastInSteps", 0xedfa_fea2_9243_44cc),
    ("iterFrom", 0x6f1c_b32c_a375_f9fc),
    ("add", 0x7efb_037c_e24e_9772),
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
    ("stepByIter", 0xbc38_a7ad_f91d_ea23),
    ("stepOf", 0x45bf_552b_6b00_c11f),
    ("flattenIter", 0x93bd_e563_27d8_42c6),
    ("fuseIter", 0x0bf8_fc11_d021_5042),
    ("revIter", 0x321a_81f5_cecc_bb2d),
    ("nextBack", 0xbc22_057d_9830_c086),
    ("nextBackOfSliceIter", 0x390b_e8db_fe54_9b97),
    ("nextBackOfRangeIter", 0xec91_3117_bf93_579d),
    ("nextBackOfInclusiveIter", 0xeb17_8561_1faa_2767),
    ("nextBackOfRangeByIter", 0x348d_c64a_c327_22df),
    ("nextBackOfOptionIter", 0x0311_279f_f639_1786),
    ("nextBackOfMappedIter", 0x3a53_93c3_7f85_b1b0),
    ("nextBackOfInspectedIter", 0xe951_439f_b39c_8707),
    ("nextBackOfFilteredIter", 0x9af0_d4eb_e334_57ad),
    ("nextBackOfFilterMappedIter", 0xba63_33c2_641b_d6e5),
    ("nextBackOfChainedIter", 0x2ea9_523e_8be2_27e2),
    ("nextBackOfFlattenedIter", 0x9881_a922_41fb_a125),
    ("programArgs", 0xf686_340b_c620_95f5),
    ("lenOf", 0xf664_d853_c59e_cf26),
    ("lenOfSliceIter", 0xfeeb_81fc_754a_28b6),
    ("lenOfRangeIter", 0xdcb4_684d_de0b_1312),
    ("lenOfInclusiveIter", 0xad52_d744_6c75_dfbc),
    ("lenOfRangeByIter", 0xed56_d8ce_2add_7869),
    ("lenOfMappedIter", 0x1aea_244f_e80c_380b),
    ("lenOfInspectedIter", 0xc8c4_1f24_4cd6_dec8),
    ("lenOfReversedIter", 0x9a11_ffe6_2bd6_c0d1),
    ("lenOfEnumeratedIter", 0x46f5_d0ea_fd27_4efb),
    ("lenOfSkippedIter", 0x57c1_1b1a_277e_ded5),
    ("lenOfTakenIter", 0xae1d_97de_2379_48a9),
    ("lenOfSpacedIter", 0x7803_aa8d_ef71_bb6b),
    ("nextBackOfSpacedIter", 0xc63b_f303_3a55_0f30),
    ("lenOfZippedIter", 0xf267_e285_552b_a9f4),
    ("zipIndexed", 0x8cc1_b279_fbd8_5117),
    ("nextBackOfEnumeratedIter", 0xedc0_4881_5d76_86f2),
    ("nextBackOfSkippedIter", 0xa261_72c6_1999_e817),
    ("nextBackOfTakenIter", 0x716e_bea1_0a7c_2542),
    ("nextBackOfZippedIter", 0x5eaa_0ff6_8791_0449),
    ("nextBackOfIndexedPairsIter", 0xd00b_8dab_5ce3_d124),
    ("nextBackOfFusedIter", 0x4a39_4a7b_da9f_e751),
    ("valuesOf", 0x4d0a_69d6_2b24_2404),
    ("countIter", 0xe559_f0fc_69df_21b8),
    ("lastIter", 0x2250_4fe5_17ed_b220),
    ("nthIter", 0xc3e2_6e20_3339_ad3e),
    ("anyIter", 0x34af_19fd_4ce8_7a56),
    ("findIter", 0x8501_fa77_73a2_ae85),
    ("rpositionIter", 0x62f4_243f_09a0_ba4f),
    ("maxByKeyIter", 0xa605_092c_c600_a717),
    ("untilNone", 0x0f08_2487_deac_45dc),
    ("collectIter", 0x3723_f272_a1fa_e084),
    ("collectText", 0xb4d6_9d39_e457_27c6),
    ("sumIter", 0x44a9_0773_3257_cab7),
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

    fn len(&self) -> usize {
        self.rest.len()
    }
}

pub fn iter_slice(values: Vec<Value>) -> Next {
    let rest = values.into_iter();
    Box::new(SliceIter { rest })
}

struct RangeIter {
    start: Value,
    end: Value,
}

impl Iterate for RangeIter {
    fn next(&mut self) -> Option<Value> {
        if self.start >= self.end {
            return None;
        }
        self.start += 1;
        Some(self.start - 1)
    }

    fn next_back(&mut self) -> Option<Value> {
        if self.start >= self.end {
            return None;
        }
        self.end -= 1;
        Some(self.end)
    }

    fn len(&self) -> usize {
        self.end.saturating_sub(self.start) as usize
    }
}

pub fn iter_range(start: Value, end: Value) -> Next {
    Box::new(RangeIter { start, end })
}

struct InclusiveIter {
    start: Value,
    end: Value,
    is_done: bool,
}

impl Iterate for InclusiveIter {
    fn next(&mut self) -> Option<Value> {
        if self.is_done {
            return None;
        }
        let next = self.start;
        self.is_done = self.start == self.end;
        self.start = self.start.wrapping_add(1);
        Some(next)
    }

    fn next_back(&mut self) -> Option<Value> {
        if self.is_done {
            return None;
        }
        let last = self.end;
        self.is_done = self.start == self.end;
        self.end = self.end.wrapping_sub(1);
        Some(last)
    }

    fn len(&self) -> usize {
        match self.is_done {
            true => 0,
            false => (self.end - self.start) as usize + 1,
        }
    }
}

pub fn iter_inclusive(start: Value, end: Value) -> Next {
    let is_done = start > end;
    Box::new(InclusiveIter {
        start,
        end,
        is_done,
    })
}

pub fn iter_from(start: Value, asked: impl Fn(Value) + 'static) -> Next {
    let mut start = start;
    Box::new(move || {
        let next = start;
        asked(next);
        start = next + 1;
        Some(next)
    })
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

    fn len(&self) -> usize {
        self.source.len()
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

struct MappedIter<F> {
    source: Next,
    change: F,
}

impl<F: Fn(Value) -> Value> Iterate for MappedIter<F> {
    fn next(&mut self) -> Option<Value> {
        self.source.next().map(&self.change)
    }

    fn next_back(&mut self) -> Option<Value> {
        self.source.next_back().map(&self.change)
    }

    fn len(&self) -> usize {
        self.source.len()
    }
}

pub fn map_iter(source: Next, change: impl Fn(Value) -> Value + 'static) -> Next {
    Box::new(MappedIter { source, change })
}

type Pair = fn(Value, Value) -> Value;

struct EnumeratedIter {
    source: Next,
    number: Value,
    pair: Pair,
}

impl Iterate for EnumeratedIter {
    fn next(&mut self) -> Option<Value> {
        let next = self.source.next()?;
        self.number += 1;
        Some((self.pair)(self.number - 1, next))
    }

    fn next_back(&mut self) -> Option<Value> {
        let last = self.source.next_back()?;
        let left = Value::try_from(self.source.len()).expect("a source is short");
        Some((self.pair)(self.number + left, last))
    }

    fn len(&self) -> usize {
        self.source.len()
    }
}

pub fn enumerate_iter(source: Next, pair: Pair) -> Next {
    let number = 0;
    Box::new(EnumeratedIter {
        source,
        number,
        pair,
    })
}

struct ZippedIter {
    left: Next,
    right: Next,
    pair: Pair,
}

impl ZippedIter {
    fn trim(&mut self) {
        let count = self.len();
        for _ in count..self.left.len() {
            self.left.next_back();
        }
        for _ in count..self.right.len() {
            self.right.next_back();
        }
    }
}

impl Iterate for ZippedIter {
    fn next(&mut self) -> Option<Value> {
        let left = self.left.next()?;
        Some((self.pair)(left, self.right.next()?))
    }

    fn next_back(&mut self) -> Option<Value> {
        self.trim();
        let (left, right) = (self.left.next_back(), self.right.next_back());
        Some((self.pair)(left?, right?))
    }

    fn len(&self) -> usize {
        self.left.len().min(self.right.len())
    }
}

pub fn zip_iter(left: Next, right: Next, pair: Pair) -> Next {
    Box::new(ZippedIter { left, right, pair })
}

struct IndexedPairsIter(ZippedIter);

impl Iterate for IndexedPairsIter {
    fn next(&mut self) -> Option<Value> {
        match self.0.len() {
            0 => None,
            1.. => self.0.next(),
        }
    }

    fn next_back(&mut self) -> Option<Value> {
        match self.0.len() {
            0 => None,
            1.. => self.0.next_back(),
        }
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

pub fn zip_indexed(left: Next, right: Next, pair: Pair) -> Next {
    Box::new(IndexedPairsIter(ZippedIter { left, right, pair }))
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

struct SkippedIter {
    source: Next,
    count: usize,
}

impl Iterate for SkippedIter {
    fn next(&mut self) -> Option<Value> {
        while self.count > 0 {
            self.source.next()?;
            self.count -= 1;
        }
        self.source.next()
    }

    fn next_back(&mut self) -> Option<Value> {
        match self.len() {
            0 => None,
            1.. => self.source.next_back(),
        }
    }

    fn len(&self) -> usize {
        self.source.len().saturating_sub(self.count)
    }
}

pub fn skip_iter(source: Next, count: usize) -> Next {
    Box::new(SkippedIter { source, count })
}

struct TakenIter {
    source: Next,
    count: usize,
}

impl Iterate for TakenIter {
    fn next(&mut self) -> Option<Value> {
        self.count = self.count.checked_sub(1)?;
        self.source.next()
    }

    fn next_back(&mut self) -> Option<Value> {
        let left = self.count.checked_sub(1)?;
        for _ in self.count..self.source.len() {
            self.source.next_back();
        }
        self.count = left;
        self.source.next_back()
    }

    fn len(&self) -> usize {
        self.source.len().min(self.count)
    }
}

pub fn take_iter(source: Next, count: usize) -> Next {
    Box::new(TakenIter { source, count })
}

struct SpacedIter {
    source: Next,
    step: usize,
    between: usize,
}

impl Iterate for SpacedIter {
    fn next(&mut self) -> Option<Value> {
        let between = std::mem::replace(&mut self.between, self.step - 1);
        for _ in 0..between {
            self.source.next()?;
        }
        self.source.next()
    }

    fn next_back(&mut self) -> Option<Value> {
        let left = self.source.len();
        let behind = match left > self.between {
            true => (left - self.between - 1) % self.step,
            false => left,
        };
        for _ in 0..behind {
            self.source.next_back();
        }
        self.source.next_back()
    }

    fn len(&self) -> usize {
        let left = self.source.len();
        match left > self.between {
            true => (left - self.between - 1) / self.step + 1,
            false => 0,
        }
    }
}

pub fn step_by_iter(source: Next, step: usize) -> Next {
    let between = 0;
    Box::new(SpacedIter {
        source,
        step,
        between,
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

    fn len(&self) -> usize {
        self.source.len()
    }
}

pub fn rev_iter(source: Next) -> Next {
    Box::new(ReversedIter { source })
}

struct FusedIter(Option<Next>);

impl FusedIter {
    fn asked(&mut self, ask: impl Fn(&mut Next) -> Option<Value>) -> Option<Value> {
        let given = ask(self.0.as_mut()?);
        if given.is_none() {
            self.0 = None;
        }
        given
    }
}

impl Iterate for FusedIter {
    fn next(&mut self) -> Option<Value> {
        self.asked(|source| source.next())
    }

    fn next_back(&mut self) -> Option<Value> {
        self.asked(|source| source.next_back())
    }
}

pub fn fuse_iter(source: Next) -> Next {
    Box::new(FusedIter(Some(source)))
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

pub struct Reversed<'a>(pub &'a mut dyn Iterate);

impl Iterate for Reversed<'_> {
    fn next(&mut self) -> Option<Value> {
        self.0.next_back()
    }

    fn next_back(&mut self) -> Option<Value> {
        self.0.next()
    }
}

pub fn nth_iter(it: &mut dyn Iterate, n: usize) -> Option<Value> {
    for _ in 0..n {
        it.next()?;
    }
    it.next()
}

pub fn any_iter(it: &mut dyn Iterate, holds: impl Fn(Value) -> bool) -> bool {
    while let Some(next) = it.next() {
        if holds(next) {
            return true;
        }
    }
    false
}

pub fn find_iter(it: &mut dyn Iterate, holds: impl Fn(Value) -> bool) -> Option<Value> {
    loop {
        let next = it.next()?;
        if holds(next) {
            return Some(next);
        }
    }
}

pub fn rposition_iter(it: &mut dyn Iterate, holds: impl Fn(Value) -> bool) -> Option<usize> {
    let mut position = it.len();
    loop {
        let last = it.next_back()?;
        position -= 1;
        if holds(last) {
            return Some(position);
        }
    }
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

pub fn until_none<T, U>(
    mut source: impl FnMut() -> Option<Option<T>>,
    gather: impl FnOnce(&mut dyn FnMut() -> Option<T>) -> U,
) -> Option<U> {
    let mut stopped = false;
    let gathered = gather(&mut || {
        let next = source();
        stopped = matches!(next, Some(None));
        next.flatten()
    });
    (!stopped).then_some(gathered)
}

pub fn collect_iter<T>(it: &mut dyn FnMut() -> Option<T>) -> Vec<T> {
    let mut values = Vec::new();
    while let Some(next) = it() {
        values.push(next);
    }
    values
}

pub fn collect_text(it: &mut dyn FnMut() -> Option<String>) -> String {
    let mut text = String::new();
    while let Some(next) = it() {
        text += &next;
    }
    text
}

pub fn sum_iter(it: &mut dyn FnMut() -> Option<usize>) -> usize {
    let mut sum = 0;
    while let Some(next) = it() {
        sum += next;
    }
    sum
}
