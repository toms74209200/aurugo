struct Level {
    value: i32,
}

struct Other {}

impl Into<Other> for Level {
    fn into(self) -> Other {
        Other {}
    }
}
