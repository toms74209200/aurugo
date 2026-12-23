fn name() -> String {
    String::from("a")
}

fn lost() {
    name()
        .push_str("b");
}
