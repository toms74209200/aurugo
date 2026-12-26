use std::convert::Infallible;

use crate::method::Method;

pub(crate) type Reading<A> = Method<reading::Alone, reading::With, Infallible, A>;
pub(crate) type Changing<A> = Method<changing::Alone, changing::With, changing::WithTwo, A>;
pub(crate) type Taking<A> = Method<taking::Alone, taking::With, taking::WithTwo, A>;

pub(crate) mod reading {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        Len,
        IsEmpty,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Element,
        Value,
        HasKey,
    }
}

pub(crate) mod changing {
    use crate::chars::Case;

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        ToAscii(Case),
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Push,
        DeleteKey,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum WithTwo {
        SetValue,
    }
}

pub(crate) mod taking {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum Alone {
        Last,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum With {
        Entry,
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(crate) enum WithTwo {
        Replaced,
    }
}
