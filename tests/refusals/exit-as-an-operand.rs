fn f(a: bool) -> bool {
    a
        || std::process::exit(1)
}
