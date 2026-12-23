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
            HelperName::ElementAt => (
                "returns the element at the index, or panics if there is none.",
                r#"[T any](values []T, index uint) T {
	return values[index]
}"#,
            ),
            HelperName::GetElement => (
                "returns the element at the index, or None if there is none.",
                r#"[T any](values []T, index uint) Option[T] {
	if index < uint(len(values)) {
		return Some(values[index])
	}
	return None[T]()
}"#,
            ),
            HelperName::PopLast => (
                "removes the last value and returns it, or None if there is none.",
                r#"[T any](values *[]T) Option[T] {
	last := len(*values) - 1
	if last < 0 {
		return None[T]()
	}
	value := (*values)[last]
	*values = (*values)[:last]
	return Some(value)
}"#,
            ),
            HelperName::Same => (
                "returns a == b.",
                r#"[T comparable](a, b T) bool {
	return a == b
}"#,
            ),
            HelperName::EqualSlices => (
                "returns a function that compares slices, and their values with equal.",
                r#"[T any](equal func(a, b T) bool) func(a, b []T) bool {
	return func(a, b []T) bool {
		if len(a) != len(b) {
			return false
		}
		for i := range a {
			if !equal(a[i], b[i]) {
				return false
			}
		}
		return true
	}
}"#,
            ),
            HelperName::EqualOptions => (
                "returns a function that compares Options, and their values with equal.",
                r#"[T any](equal func(a, b T) bool) func(a, b Option[T]) bool {
	return func(a, b Option[T]) bool {
		if a.some && b.some {
			return equal(a.value, b.value)
		}
		return a.some == b.some
	}
}"#,
            ),
            HelperName::EqualResults => (
                "returns a function that compares Results, and what is inside with the two functions.",
                r#"[T, E any](equal func(a, b T) bool, equalErr func(a, b E) bool) func(a, b Result[T, E]) bool {
	return func(a, b Result[T, E]) bool {
		switch {
		case a.ok != b.ok:
			return false
		case a.ok:
			return equal(a.value, b.value)
		default:
			return equalErr(a.err, b.err)
		}
	}
}"#,
            ),
            HelperName::Itself => (
                "returns its argument.",
                r#"[T any](value T) T {
	return value
}"#,
            ),
            HelperName::CloneSlices => (
                "returns a function that copies a slice, and its values with clone.",
                r#"[T any](clone func(value T) T) func(values []T) []T {
	return func(values []T) []T {
		cloned := make([]T, len(values))
		for i, value := range values {
			cloned[i] = clone(value)
		}
		return cloned
	}
}"#,
            ),
            HelperName::CloneOptions => (
                "returns a function that copies an Option, and its value with clone.",
                r#"[T any](clone func(value T) T) func(o Option[T]) Option[T] {
	return func(o Option[T]) Option[T] {
		if o.some {
			return Some(clone(o.value))
		}
		return o
	}
}"#,
            ),
            HelperName::CloneResults => (
                "returns a function that copies a Result, and what is inside with the two functions.",
                r#"[T, E any](clone func(value T) T, cloneErr func(err E) E) func(r Result[T, E]) Result[T, E] {
	return func(r Result[T, E]) Result[T, E] {
		if r.ok {
			return Ok[E](clone(r.value))
		}
		return Err[T](cloneErr(r.err))
	}
}"#,
            ),
        }
    }
}
