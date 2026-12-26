mod sample;

fn main() {
    for b in 0..=255 {
        println!(
            "{b} {} {} {}",
            sample::class(b),
            sample::chosen(b, true),
            sample::chosen(b, false)
        );
    }
    println!("{:?}", sample::tokens(b"Let x_Y = 12*34;\t\xff 7"));
    sample::values();
}
