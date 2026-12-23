use std::io::{Error, Result};

pub fn after_clean_up(done: Result<()>, cleaned: Result<()>) -> Result<()> {
    match (done, cleaned) {
        (Err(error), Err(left)) => {
            let text = format!("{error}; the clean-up after it failed too: {left}");
            Err(Error::new(error.kind(), text))
        }
        (done, cleaned) => done.and(cleaned),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::{BuildHasher, RandomState};

    #[test]
    fn when_after_clean_up_with_each_outcome_then_returns_every_error() {
        let random = RandomState::new();
        let [first, second] = ["first", "second"].map(|text| random.hash_one(text).to_string());
        let failed = |text: &String| Err(Error::other(text.clone()));
        let both = format!("{first}; the clean-up after it failed too: {second}");
        let cases = [
            (Ok(()), Ok(()), None),
            (failed(&first), Ok(()), Some(first.clone())),
            (Ok(()), failed(&second), Some(second.clone())),
            (failed(&first), failed(&second), Some(both)),
        ];
        for (done, cleaned, expected) in cases {
            let found = after_clean_up(done, cleaned).err();
            assert_eq!(found.map(|error| error.to_string()), expected);
        }
    }
}
