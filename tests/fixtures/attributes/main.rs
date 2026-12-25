mod sample;

use sample::kinds::Way;
use sample::{Place, Steps, count, half, moved, old_half, sums};

fn main() {
    println!("half {} {}", half(9), old_half(7));
    for way in [Way::Still, Way::By(3), Way::To { x: 250 }] {
        let place = moved(&Place { x: 1, y: 2 }, &way);
        println!("moved {} {} {}", place.x, place.y, way.steps());
    }
    println!("twice {}", Way::By(4).twice());
    println!("count {}", count(&vec!["a", "b"]));
    println!("sums {:?}", sums(&[2, 5]));
}
