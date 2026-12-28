mod sample;

fn main() {
    let bounds = [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12];
    let largest = [
        usize::MAX - 1,
        usize::MAX,
        usize::MAX / 2,
        usize::MAX / 2 + 1,
    ];
    let every = [&bounds[..], &largest[..]].concat();
    for &start in &every {
        for &end in &every {
            for length in 0..5 {
                println!("{start} {end} {length}");
                sample::of_slices(&[7, 8, 9, 10][..length], start, end);
            }
            for text in ["", "abc", "aé€😀", "€"] {
                sample::of_texts(text, start, end);
            }
            sample::of_other_receivers(start, end);
            sample::by_values(&[7, 8, 9], start, end);
        }
    }
    for &start in &bounds {
        for &end in &bounds {
            println!("{start} {end}");
            for values in [&[1, 2, 3, 4][..], &[1], &[]] {
                sample::in_order(values, start, end);
                sample::what_comes_after(values, start, end);
            }
            sample::beside_changes(start, end);
        }
    }
}
