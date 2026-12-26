const fn top() -> isize {
    9
}

enum Level {
    Low,
    High = top(),
}
