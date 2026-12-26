use std::iter::{Chain, Once};
use std::vec::IntoIter;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AtLeastOne<T> {
    pub(crate) first: T,
    pub(crate) more: Vec<T>,
}

impl<T> AtLeastOne<T> {
    pub(crate) fn only(first: T) -> Self {
        let more = Vec::new();
        AtLeastOne { first, more }
    }

    pub(crate) fn new(items: impl IntoIterator<Item = T>) -> Option<Self> {
        let mut items = items.into_iter();
        let first = items.next()?;
        let more = items.collect();
        Some(AtLeastOne { first, more })
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> + Clone {
        std::iter::once(&self.first).chain(&self.more)
    }

    pub(crate) fn borrowed(&self) -> AtLeastOne<&T> {
        AtLeastOne {
            first: &self.first,
            more: self.more.iter().collect(),
        }
    }

    pub(crate) fn try_map<U>(
        self,
        mut change: impl FnMut(T) -> Option<U>,
    ) -> Option<AtLeastOne<U>> {
        Some(AtLeastOne {
            first: change(self.first)?,
            more: self.more.into_iter().map(change).collect::<Option<_>>()?,
        })
    }

    pub(crate) fn map<U>(self, mut change: impl FnMut(T) -> U) -> AtLeastOne<U> {
        AtLeastOne {
            first: change(self.first),
            more: self.more.into_iter().map(change).collect(),
        }
    }

    pub(crate) fn followed_by(mut self, next: Self) -> Self {
        self.more.extend(next);
        self
    }
}

impl<T, E> AtLeastOne<Result<T, E>> {
    pub(crate) fn transposed(self) -> Result<AtLeastOne<T>, E> {
        Ok(AtLeastOne {
            first: self.first?,
            more: self.more.into_iter().collect::<Result<_, _>>()?,
        })
    }
}

impl<T> IntoIterator for AtLeastOne<T> {
    type Item = T;
    type IntoIter = Chain<Once<T>, IntoIter<T>>;

    fn into_iter(self) -> Self::IntoIter {
        std::iter::once(self.first).chain(self.more)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_new_with_items_then_returns_none_only_without_any() {
        let cases = [
            (vec![], None),
            (
                vec![1],
                Some(AtLeastOne {
                    first: 1,
                    more: vec![],
                }),
            ),
            (
                vec![1, 2, 3],
                Some(AtLeastOne {
                    first: 1,
                    more: vec![2, 3],
                }),
            ),
        ];
        for (items, expected) in cases {
            assert_eq!(AtLeastOne::new(items), expected);
        }
    }

    #[test]
    fn when_only_with_item_then_returns_it_without_more() {
        let expected = AtLeastOne {
            first: 1,
            more: vec![],
        };
        assert_eq!(AtLeastOne::only(1), expected);
    }

    #[test]
    fn when_iter_with_many_items_then_returns_the_first_before_the_others() {
        let items = AtLeastOne {
            first: 1,
            more: vec![2, 3],
        };
        assert_eq!(items.iter().copied().collect::<Vec<_>>(), [1, 2, 3]);
    }

    #[test]
    fn when_map_with_change_then_returns_changed_items_in_order() {
        let items = AtLeastOne {
            first: 1,
            more: vec![2, 3],
        };
        let expected = AtLeastOne {
            first: 2,
            more: vec![4, 6],
        };
        assert_eq!(items.map(|item| item * 2), expected);
    }

    #[test]
    fn when_try_map_with_change_then_returns_none_if_it_fails_for_any_item() {
        let cases = [
            ([1, 2, 3], None),
            ([4, 2, 3], None),
            ([4, 2, 1], None),
            (
                [4, 5, 6],
                Some(AtLeastOne {
                    first: 3,
                    more: vec![4, 5],
                }),
            ),
        ];
        for ([first, second, third], expected) in cases {
            let more = vec![second, third];
            let items = AtLeastOne { first, more };
            let changed = items
                .borrowed()
                .try_map(|item| (*item > 3).then_some(item - 1));
            assert_eq!(changed, expected, "{first} {second} {third}");
        }
    }

    #[test]
    fn when_transposed_with_results_then_returns_all_items_or_the_first_error() {
        let cases = [
            ([Ok(1), Ok(2), Ok(3)], Ok((1, vec![2, 3]))),
            ([Err('a'), Ok(2), Err('b')], Err('a')),
            ([Ok(1), Err('b'), Err('c')], Err('b')),
        ];
        for ([first, second, third], expected) in cases {
            let more = vec![second, third];
            let expected = expected.map(|(first, more)| AtLeastOne { first, more });
            assert_eq!(AtLeastOne { first, more }.transposed(), expected);
        }
    }

    #[test]
    fn when_followed_by_with_other_items_then_returns_all_in_order() {
        let [left, right] = [(1, 2), (3, 4)].map(|(first, second)| AtLeastOne {
            first,
            more: vec![second],
        });
        let expected = AtLeastOne {
            first: 1,
            more: vec![2, 3, 4],
        };
        assert_eq!(left.followed_by(right), expected);
    }
}
