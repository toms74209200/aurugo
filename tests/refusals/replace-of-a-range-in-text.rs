fn f(a: &mut String) {
    a.push('b');
    a.replace_range(1..=1, "c");
}
