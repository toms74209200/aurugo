pub struct Meters(u32);

impl std::str::FromStr for Meters {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Meters(text.parse()?))
    }
}
