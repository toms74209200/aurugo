#[repr(u8)]
#[expect(overflowing_literals, reason = "shown")]
pub enum Level {
    Low,
    High = 256,
}
