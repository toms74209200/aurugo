mod sample;

use sample::{Area, Mark, Shape, Size, Square};

fn marked(_: &dyn Mark) -> &str {
    "marked"
}

fn areas(area: &dyn Area) -> String {
    let areas = (area.area(), area.doubled(), area.is_larger(3), area.name());
    format!("{} {} {} {}", areas.0, areas.1, areas.2, areas.3)
}

fn main() {
    for a in [0, 1, 3, 9] {
        println!("of_square {}", sample::of_square(a, a + 1));
        println!("of_size {}", sample::of_size(Size::Small, a));
        println!("of_size {}", sample::of_size(Size::Large, a));
        println!("of_shape {}", sample::of_shape(a));
        println!("names {}", sample::names(a).join(" "));
        println!("ended {}", sample::after_end(a));
        println!("areas {}", areas(&Square::new(a)));
        println!("shape {}", Shape::Wide(a, 2).doubled());
    }
    println!("areas {}", areas(&Size::Small));
    println!("areas {}", areas(&Size::Large));
    println!("{}", marked(&Square::new(1)));
}
