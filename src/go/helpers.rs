use crate::names::HelperName;

impl HelperName {
    pub(super) fn definition(self) -> (&'static str, &'static str) {
        match self {
            HelperName::Add => (
                "returns a + b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	sum := a + b
	if (sum < a) != (b < 0) {
		panic("attempt to add with overflow")
	}
	return sum
}"#,
            ),
            HelperName::Sub => (
                "returns a - b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	difference := a - b
	if (difference > a) != (b < 0) {
		panic("attempt to subtract with overflow")
	}
	return difference
}"#,
            ),
            HelperName::Mul => (
                "returns a * b, or panics if T cannot hold it.",
                r#"[T integer](a, b T) T {
	product := a * b
	if b != 0 && (product/b != a || a < 0 && b < 0 && product < 0) {
		panic("attempt to multiply with overflow")
	}
	return product
}"#,
            ),
            HelperName::Div => (
                "returns a / b, or panics if b is 0 or T cannot hold the result.",
                r#"[T integer](a, b T) T {
	quotient := a / b
	if a < 0 && b < 0 && quotient < 0 {
		panic("attempt to divide with overflow")
	}
	return quotient
}"#,
            ),
            HelperName::Rem => (
                "returns a % b, or panics if b is 0 or T cannot hold a / b.",
                r#"[T integer](a, b T) T {
	if a < 0 && b < 0 && a/b < 0 {
		panic("attempt to calculate the remainder with overflow")
	}
	return a % b
}"#,
            ),
            HelperName::Neg => (
                "returns -a, or panics if T cannot hold it.",
                r#"[T integer](a T) T {
	if a < 0 && -a < 0 {
		panic("attempt to negate with overflow")
	}
	return -a
}"#,
            ),
        }
    }
}
