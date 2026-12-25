struct Meters(u8);

struct Length {
    meters: Box<Meters>,
}

impl From<Box<Meters>> for Length {
    fn from(meters: Box<Meters>) -> Self {
        Length { meters }
    }
}

fn converted(meters: Box<Meters>) -> Length {
    let length = meters.into();
    length
}
