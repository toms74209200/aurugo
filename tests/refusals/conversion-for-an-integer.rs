struct Level {
    value: i32,
}

impl From<Level> for i32 {
    fn from(level: Level) -> i32 {
        level.value
    }
}
