mod sample;

fn main() {
    for text in [sample::many_lines(), sample::raw(), sample::joined_lines()] {
        let bytes: String = text.bytes().map(|byte| format!("{byte:02x}")).collect();
        println!("{bytes}");
    }
}
