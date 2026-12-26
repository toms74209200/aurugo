fn sum() -> u8 {
    let a = {
        const STEP: u8 = 1;
        STEP
    };
    const STEP: u8 = 2;
    a + STEP
}
