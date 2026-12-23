pub struct Shape;

pub fn count(shapes: Vec<Shape>) -> u8 {
    let mut count = 0;
    for Shape in shapes {
        count += 1;
    }
    count
}
