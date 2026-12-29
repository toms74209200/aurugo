fn sum() -> Option<usize> {
    let mut count = 1;
    let mut next = move || {
        count += 1;
        count
    };
    let mut added = |value: Option<usize>| -> Option<usize> {
        let mut other = next;
        let sum = other();
        let value = value?;
        next = other;
        Some(sum + value)
    };
    added(None);
    added(Some(5))
}
