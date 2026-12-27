mod sample;

fn main() {
    let lists: [&[i32]; 5] = [&[], &[1], &[2, 5], &[3, 4, 6], &[1, 2, 3, 4]];
    for values in lists {
        for others in lists {
            for count in 0..4 {
                sample::shown(values, others, count);
            }
        }
    }
}
