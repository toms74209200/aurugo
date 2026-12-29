fn sums(numbers: &[i32], first: &mut i32, second: &mut i32) -> Vec<i32> {
    let mut total = first;
    let mut sums = Vec::new();
    sums.extend(
        numbers
            .iter()
            .map(|number| {
                *total += number;
                *total
            })
            .take({
                total = second;
                2
            }),
    );
    *total += 1;
    sums
}
