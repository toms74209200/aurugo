mod sample;

use sample::Square;

fn main() {
    println!("{}", sample::calls());
    println!("{}", sample::total(&Square { side: 3 }, Square { side: 4 }));
    println!("{:?}", sample::repeated("a", 5i8));
    println!("{}", sample::is_between(&5u8, 2, 1));
}
