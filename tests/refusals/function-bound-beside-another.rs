fn show(a: impl Fn() + std::fmt::Debug) {
    a()
}
