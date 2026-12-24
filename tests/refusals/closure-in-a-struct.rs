struct Rule<F> {
    change: F,
}
fn sum(a: u8) -> u8 {
    let rule = Rule {
        change: |b: u8| a + b,
    };
    (rule.change)(1)
}
