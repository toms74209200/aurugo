#[path = "sample.rs"]
mod sample;

use sample::shape::Shape;
use sample::*;

fn main() {
    for side in [2, 7] {
        let shapes = sample::shapes(side);
        for greeting in sample::greetings(&shapes) {
            println!("greeting {greeting}");
        }
        for shape in &shapes {
            println!("width {}", sample::width(shape));
            println!("area {}", sample::area(shape));
            println!("is dot {}", *shape == Shape::Dot);
        }
        println!("feet {}", sample::width(&sample::in_feet(side)));
    }
    let size: Size = sample::wide();
    println!("wide {}", size.area());
}
