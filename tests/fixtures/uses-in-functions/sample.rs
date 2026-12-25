use tools::Point as Place;

pub mod tools {
    pub use self::size_of_tools as size;
    pub use inner::deep;

    pub fn size_of_tools() -> u8 {
        2
    }

    pub fn late() -> u8 {
        7
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Point(pub u16);

    pub enum Way {
        Up,
        Down(u8),
    }

    pub mod inner {
        pub use self::size_of_inner as size;

        pub fn size_of_inner() -> u8 {
            1
        }

        pub mod deep {
            pub fn size_of_deep() -> u8 {
                20
            }
        }
    }

    pub mod tools {
        pub use self::size_of_inner_tools as size;

        pub fn size_of_inner_tools() -> u8 {
            40
        }
    }
}

pub mod other {
    pub use self::size_of_other as size;

    pub mod inner {
        pub use self::size_of_other_inner as size;

        pub fn size_of_other_inner() -> u8 {
            60
        }
    }

    pub struct Vec {
        pub len: u8,
    }

    pub fn size_of_other() -> u8 {
        9
    }
}

pub mod loud {
    pub trait Loud {
        fn name(&self) -> String;
    }

    impl Loud for super::Place {
        fn name(&self) -> String {
            format!("loud {}", self.0)
        }
    }
}

pub mod quiet {
    pub trait Quiet {
        fn name(&self) -> String;
    }

    impl Quiet for super::Place {
        fn name(&self) -> String {
            format!("quiet {}", self.0)
        }
    }
}

fn size() -> u8 {
    3
}

pub fn before_its_line() -> u8 {
    let first = late() * 10;
    use tools::late;
    first + late()
}

pub fn over_the_function() -> u8 {
    let outer = size();
    let inner = {
        use tools::size;
        size()
    };
    outer * 10 + inner
}

pub fn over_a_parameter(size: u8) -> u8 {
    let inner = {
        use tools::size;
        size() + 1
    };
    size * 10 + inner
}

pub fn under_a_local() -> u8 {
    use tools::size;
    let first = size();
    let size = 5;
    let change = |size: u8| size + 1;
    first * 50 + size * 10 + change(size)
}

pub fn in_a_message(size: u8) -> String {
    use tools::inner::size as inner_size;
    let text = format!("{size}");
    {
        use tools::size;
        let one = size();
        let size = inner_size();
        format!("{text} {one} {size}")
    }
}

pub fn of_another_use() -> u8 {
    use inner::size;
    use other::inner;
    use tools as other_tools;
    size() + other_tools::size()
}

pub fn of_its_own_name() -> u8 {
    let outer = tools::size();
    use tools::tools;
    outer + tools::size()
}

pub fn of_everything(size: u8) -> u8 {
    let outer = {
        use other::*;
        use tools::late as size;
        let vec = Vec { len: size() };
        vec.len
    };
    let vec: Vec<u8> = vec![outer, size];
    vec[0] * 10 + vec[1]
}

pub fn over_a_type_parameter<Point: Clone>(value: &Point) -> (Point, u16) {
    let number = {
        use tools::Point;
        let point: Point = Point(8);
        point.0
    };
    (value.clone(), number)
}

pub fn over_a_function_type<Point: Fn(u8) -> u8>(change: Point) -> u8 {
    let point = {
        use tools::Point;
        let points: Vec<Point> = Vec::new();
        points.len() as u8
    };
    change(point)
}

pub fn of_variants(count: u8) -> u8 {
    use tools::Way::{self, *};
    let way: Way = if count > 3 { Up } else { Down(count) };
    match way {
        Up => 100,
        Down(count) => count,
    }
}

pub fn of_traits(place: Place) -> String {
    let loud = {
        use loud::Loud;
        place.name()
    };
    let quiet = {
        use quiet::Quiet as _;
        place.name()
    };
    loud + " " + &quiet
}

pub fn of_a_module_inside() -> u8 {
    use self::tools::inner;
    use self::tools::{self as kit, deep};
    inner::size() + deep::size_of_deep() + kit::late()
}

pub fn in_a_loop_or_a_closure(count: u8) -> u8 {
    let mut total = 0;
    for turn in 0..count {
        use tools::size;
        total += size() + turn;
    }
    let of_closure = |start: u8| {
        use tools::inner::*;
        start + size()
    };
    match total {
        0 => {
            use other::size;
            size()
        }
        _ => of_closure(total) + size(),
    }
}

pub fn of_the_library(text: &str) -> usize {
    use std::collections::{self, HashMap as Map};
    use std::string;
    let mut lengths: Map<string::String, usize> = collections::HashMap::new();
    lengths.insert(string::String::from(text), text.len());
    let length = match lengths.get(text) {
        Some(length) => *length,
        None => 0,
    };
    length * 10 + lengths.len()
}
