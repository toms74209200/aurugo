use shape::Shape;
use shape::Shape::Dot;
use shape::Shape::Square;
use units::meters;

pub use shape::sizes::Size;

pub mod shape {
    use super::units::Unit;
    use crate::Named;

    #[derive(Debug, Clone, PartialEq)]
    pub enum Shape {
        Dot,
        Square(u8),
        Line { length: u8, unit: Unit },
    }

    impl Shape {
        pub fn of_length(length: u8) -> Self {
            Shape::Line {
                length,
                unit: Unit::Meter,
            }
        }
    }

    impl Named for Shape {
        fn name(&self) -> String {
            match self {
                Self::Dot => "dot".to_string(),
                Self::Square(_) => "square".to_string(),
                Self::Line { .. } => "line".to_string(),
            }
        }
    }

    pub mod sizes {
        use super::Shape;

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct Size {
            pub width: u8,
            pub height: u8,
        }

        impl Size {
            pub fn new(width: u8, height: u8) -> Size {
                Size { width, height }
            }

            pub fn area(&self) -> u8 {
                super::super::units::product(self.width, self.height)
            }
        }

        impl From<u8> for Size {
            fn from(side: u8) -> Size {
                Size::new(side, side)
            }
        }

        pub fn size_of(shape: &Shape) -> Size {
            match shape {
                super::Shape::Dot => Size::new(1, 1),
                Shape::Square(side) => Size::from(*side),
                crate::shape::Shape::Line { length, .. } => Size {
                    width: *length,
                    height: 1,
                },
            }
        }
    }
}

pub trait Named {
    fn name(&self) -> String;

    fn greeting(&self) -> String {
        if polite(1) > 2 {
            return "nobody".to_string();
        }
        self.name()
    }
}

fn polite(times: u8) -> u8 {
    times + 1
}

pub mod units {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Unit {
        Meter,
        Foot,
    }

    pub fn product(a: u8, b: u8) -> u8 {
        a * b
    }

    pub fn meters(length: u8, unit: Unit) -> u8 {
        match unit {
            Unit::Meter => length,
            Unit::Foot => length / 3,
        }
    }

    pub mod empty {}
}

pub fn shapes(side: u8) -> Vec<Shape> {
    vec![Dot, Square(side), Shape::of_length(side)]
}

pub fn width(shape: &Shape) -> u8 {
    match shape {
        Dot => 1,
        Square(side) => *side,
        Shape::Line { length, unit } => meters(*length, *unit),
    }
}

pub fn area(shape: &Shape) -> u8 {
    shape::sizes::size_of(shape).area()
}

pub fn in_feet(length: u8) -> Shape {
    self::Shape::Line {
        length,
        unit: units::Unit::Foot,
    }
}

pub fn wide() -> Size {
    shape::sizes::Size { width: 9, height: 2 }
}

pub fn greetings(shapes: &[Shape]) -> Vec<String> {
    let mut greetings = Vec::new();
    for shape in shapes {
        greetings.push(shape.greeting());
    }
    greetings
}
