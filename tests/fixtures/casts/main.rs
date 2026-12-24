#[expect(
    overflowing_literals,
    reason = "rustc refuses the literals it can see, and the fixture shows that Go keeps their bits"
)]
mod sample;

fn main() {
    for a in [i8::MIN, -1, 0, 1, 77, i8::MAX, -100] {
        println!("of_i8 {}", sample::of_i8(a));
    }
    for a in [0, 1, 129, u8::MAX] {
        println!("of_u8 {}", sample::of_u8(a));
    }
    for a in [i16::MIN, -1, 0, 1, 77, i16::MAX, -100] {
        println!("of_i16 {}", sample::of_i16(a));
    }
    for a in [0, 1, 129, u16::MAX, 300] {
        println!("of_u16 {}", sample::of_u16(a));
    }
    for a in [i32::MIN, -1, 0, 1, 77, i32::MAX, -300, 65_535] {
        println!("of_i32 {}", sample::of_i32(a));
    }
    for a in [0, 1, 129, u32::MAX, 300, 65_535, 65_536] {
        println!("of_u32 {}", sample::of_u32(a));
    }
    for a in [i64::MIN, -1, 0, 1, 77, i64::MAX, -300, 65_535, 1 << 40, -(1 << 33) - 1] {
        println!("of_i64 {}", sample::of_i64(a));
    }
    for a in [0, 1, 129, u64::MAX, 300, 65_535, 65_536, 1 << 40, 1 << 63] {
        println!("of_u64 {}", sample::of_u64(a));
    }
    for a in [isize::MIN, -1, 0, 1, 77, isize::MAX, -300, 65_535, 1 << 40, -(1 << 33) - 1] {
        println!("of_isize {}", sample::of_isize(a));
    }
    for a in [0, 1, 129, usize::MAX, 300, 65_535, 65_536, 1 << 40, 1 << 63] {
        println!("of_usize {}", sample::of_usize(a));
    }
    for a in [false, true] {
        println!("of_bool {} {}", sample::of_bool(a, 2), sample::of_bool(a, 3));
    }
    let numbers = [i32::MIN + 1, -70_000, -300, -129, -1, 0, 1, 4, 127, 128, 255, 256, 300, 65_535, i32::MAX - 1];
    for a in numbers {
        println!("chains {}", sample::chains(a));
        println!("effects {}", sample::effects(a));
        println!("in_a_match {}", sample::in_a_match(a));
        for b in [0, 1, 127, 128, 254] {
            println!("precedence {}", sample::precedence(a, b));
            println!("with_bits {}", sample::with_bits(a as u32, b));
            println!("counts {}", sample::counts(a as u32, b as u64 * 77));
            println!("compound {}", sample::compound(b, a & 383));
        }
        println!("of_references {}", sample::of_references(&a, &[1, 40_000, 65_535]));
        println!("target_from_the_type {}", sample::target_from_the_type(a as u32));
    }
    println!("of_literals {}", sample::of_literals(6));
    println!("indexes {} {}", sample::indexes(&[1, 2, 4], 0), sample::indexes(&[1, 2, 4], 2));
    println!("lengths {} {}", sample::lengths("é", &[]), sample::lengths("", &[1, 2, 3]));
    println!("typed_later {}", sample::typed_later(&[1000, 257, 70_000], -9));
}
