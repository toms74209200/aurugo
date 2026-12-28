use std::ops::RangeInclusive;

fn f(a: RangeInclusive<u8>) -> (u8, u8) {
    a
        .into_inner()
}
