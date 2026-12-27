mod sample;

fn main() {
    let lists: [&[i32]; 6] = [&[], &[1], &[2, 5], &[3, 4, 6], &[1, 2, 3, 4], &[3, 3]];
    let texts = ["", "b", "abé \r\nc bb\n\n", "é éb x\ny ", " 世b界 é"];
    for (index, values) in lists.iter().enumerate() {
        for others in lists {
            sample::shown(values, others, texts[index % 5]);
            for order in 0..64 {
                let order: Vec<bool> = (0..6).map(|bit| order >> bit & 1 == 0).collect();
                sample::both_ends(values, others, &order);
            }
        }
    }
}
