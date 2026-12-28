fn first_steps(numbers: &mut std::ops::Range<u8>) -> Vec<u8> {
    numbers
        .step_by(2).take(3).collect()
}
