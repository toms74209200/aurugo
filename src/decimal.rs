use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Decimal {
    written: String,
    pub(crate) single: f32,
    pub(crate) double: f64,
}

impl Eq for Decimal {}

impl Hash for Decimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.written.hash(state);
    }
}

#[derive(Debug, PartialEq)]
pub(crate) struct NotDecimal;

impl TryFrom<&str> for Decimal {
    type Error = NotDecimal;

    fn try_from(digits: &str) -> Result<Self, NotDecimal> {
        let digits = digits.replace('_', "").to_ascii_lowercase();
        let written = match digits.find(['.', 'e']) {
            None => digits + ".0",
            Some(_) if digits.ends_with('.') => digits + "0",
            Some(_) => digits,
        };
        let single = written.parse().map_err(|_| NotDecimal)?;
        let double = written.parse().map_err(|_| NotDecimal)?;
        let written = match double {
            0.0 => "0.0".to_string(),
            _ => written,
        };
        Ok(Decimal {
            written,
            single,
            double,
        })
    }
}

impl From<f64> for Decimal {
    fn from(double: f64) -> Self {
        Decimal {
            written: format!("{double:?}"),
            single: double as f32,
            double,
        }
    }
}

impl std::fmt::Display for Decimal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.written)
    }
}

impl Decimal {
    pub(crate) fn zero() -> Self {
        Decimal {
            written: "0.0".to_string(),
            single: 0.0,
            double: 0.0,
        }
    }

    pub(crate) fn below_zero(&self) -> Option<Self> {
        (self.single > 0.0).then(|| self.compared_below_zero())
    }

    pub(crate) fn compared_below_zero(&self) -> Self {
        let written = match self.double {
            0.0 => self.written.clone(),
            _ => format!("-{}", self.written),
        };
        Decimal {
            written,
            single: -self.single,
            double: -self.double,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_try_from_with_digits_then_returns_them_as_a_float_of_go() {
        let cases = [
            ("1.5", "1.5"),
            ("1", "1.0"),
            ("1.", "1.0"),
            ("1_000.2_5", "1000.25"),
            ("1e3", "1e3"),
            ("2.5E-_7", "2.5e-7"),
            ("007", "007.0"),
            ("0e5", "0.0"),
            ("1e-999999999999", "0.0"),
        ];
        for (digits, expected) in cases {
            let decimal = Decimal::try_from(digits).unwrap();
            assert_eq!(decimal.to_string(), expected);
        }
    }

    #[test]
    fn when_from_with_number_then_returns_the_fewest_digits_that_name_it() {
        let cases = [
            (0.1, "0.1"),
            (2.0, "2.0"),
            (f64::EPSILON, "2.220446049250313e-16"),
        ];
        for (number, expected) in cases {
            let decimal = Decimal::from(number);
            assert_eq!(decimal, Decimal::try_from(expected).unwrap());
        }
    }

    #[test]
    fn when_try_from_with_other_text_then_returns_error() {
        for text in ["a", "1.a", "1e", "0x1.5"] {
            assert_eq!(Decimal::try_from(text), Err(NotDecimal), "{text}");
        }
    }

    #[test]
    fn when_below_zero_with_number_then_returns_none_where_a_type_can_round_it_to_zero() {
        let cases = [
            ("1.5", Some("-1.5")),
            ("1e-45", Some("-1e-45")),
            ("1e-46", None),
            ("0.0", None),
        ];
        for (digits, expected) in cases {
            let below = Decimal::try_from(digits).unwrap().below_zero();
            let below = below.map(|below| below.to_string());
            assert_eq!(below.as_deref(), expected, "{digits}");
        }
    }

    #[test]
    fn when_compared_below_zero_with_zero_then_returns_an_equal_number_with_the_other_sign() {
        let zero = Decimal::zero();
        let below = zero.compared_below_zero();
        assert!(below.single.is_sign_negative() && below.double.is_sign_negative());
        assert_eq!(below, zero);
    }

    #[test]
    fn when_compared_below_zero_with_number_then_returns_it_unsigned_only_if_it_is_zero_as_f64() {
        let cases = [
            ("1.5", "-1.5"),
            ("1e-46", "-1e-46"),
            ("5e-324", "-5e-324"),
            ("1e-324", "0.0"),
            ("0.0", "0.0"),
        ];
        for (digits, expected) in cases {
            let below = Decimal::try_from(digits).unwrap().compared_below_zero();
            assert_eq!(below.to_string(), expected, "{digits}");
        }
    }
}
