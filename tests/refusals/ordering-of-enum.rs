#[derive(PartialEq, PartialOrd)]
enum Level {
    Low,
    High,
}

fn lower(a: Level, b: Level) -> bool {
    a < b
}
