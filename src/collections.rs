use crate::method::Method;

pub(crate) type Reading<A> = Method<reading::Alone, reading::With, reading::WithTwo, A>;
pub(crate) type Changing<A> = Method<changing::Alone, changing::With, changing::WithTwo, A>;
pub(crate) type Taking<A> = Method<taking::Alone, taking::With, taking::WithTwo, A>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Called<P, R> {
    Reading(Reading<P>, R),
    Changing(Changing<P>),
    Taking(Taking<P>, R),
}

impl<P, R> Called<P, R> {
    pub(crate) fn given<A>(self, arguments: &[A]) -> Option<Called<(P, &A), R>> {
        Some(match self {
            Called::Reading(method, returned) => {
                Called::Reading(method.given(arguments)?, returned)
            }
            Called::Changing(method) => Called::Changing(method.given(arguments)?),
            Called::Taking(method, returned) => Called::Taking(method.given(arguments)?, returned),
        })
    }
}

pub(crate) mod reading {
    use crate::maps::Combination;
    use crate::primitive::{Limit, PartOf};
    use crate::texts;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        Len,
        IsEmpty,
        First,
        Last,
        ToVec,
        ConcatTexts,
        ConcatSlices,
        ConcatChars,
        Members,
        Values,
        Entries,
        IsSorted,
        OfText(texts::Alone),
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Element,
        PartFrom(PartOf),
        Contains,
        JoinTexts,
        JoinSlices,
        Value,
        HasKey,
        Combined(Combination),
        IsSubset,
        IsSuperset,
        IsDisjoint,
        OfText(texts::With),
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum WithTwo {
        ReplacedText(texts::By),
        Part(PartOf, Limit),
    }
}

pub(crate) mod changing {
    use crate::chars::Case;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        ToAscii(Case),
        TextToAscii(Case),
        Reverse,
        Sort,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Push,
        AddMember,
        DeleteKey,
        Truncate,
        TruncateText,
        Extend,
        ExtendCloned,
        Append,
        Retain,
        RetainEntries,
        CopyEntries,
        InsertEntries,
        InsertMembers,
        RetainMembers,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum WithTwo {
        SetValue,
        Insert,
        InsertText,
        Swap,
    }
}

pub(crate) mod taking {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        Last,
        LastChar,
        Entries,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Entry,
        Added,
        Member,
        Element,
        Char,
        ElementBySwap,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum WithTwo {
        Replaced,
    }
}
