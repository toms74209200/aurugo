pub fn half(a: u8) -> u8 {
    a / 2
}

#[cfg(test)]
mod more;

pub mod inner {
    pub fn third(a: u8) -> u8 {
        a / 3
    }

    #[cfg(test)]
    pub(crate) mod tests {
        use super::*;
        use std::collections::BTreeMap;

        const CASES: [(u8, u8); 2] = [(9, 3), (2, 0)];

        #[should_panic(expected = "}")]
        #[test]
        fn when_third_with_number_then_returns_it() {
            let braces = ['{', '}'];
            for (a, expected) in CASES {
                assert_eq!(third(a), expected, "{a} {braces:?} }}");
            }
            let _: BTreeMap<u8, f64> = BTreeMap::new();
            panic!("}}");
        }
    }
}

pub fn sixth(a: u8) -> u8 {
    half(inner::third(a))
}

#[cfg(test)]
mod tests {}
