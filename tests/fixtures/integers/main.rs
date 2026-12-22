mod sample;

fn main() {
    println!(
        "limits_i8 {} {}",
        sample::limit_i8(false),
        sample::limit_i8(true)
    );
    for a in [i8::MIN, i8::MIN + 1, -1, 0, 1, i8::MAX - 1, i8::MAX] {
        for b in [i8::MIN, i8::MIN + 1, -1, 0, 1, i8::MAX - 1, i8::MAX] {
            println!(
                "i8 {a} {b} {} {}",
                sample::exceeds_i8(a, b),
                sample::largest_i8(a, b)
            );
        }
    }
    println!(
        "limits_i16 {} {}",
        sample::limit_i16(false),
        sample::limit_i16(true)
    );
    for a in [i16::MIN, i16::MIN + 1, -1, 0, 1, i16::MAX - 1, i16::MAX] {
        for b in [i16::MIN, i16::MIN + 1, -1, 0, 1, i16::MAX - 1, i16::MAX] {
            println!(
                "i16 {a} {b} {} {}",
                sample::exceeds_i16(a, b),
                sample::largest_i16(a, b)
            );
        }
    }
    println!(
        "limits_i32 {} {}",
        sample::limit_i32(false),
        sample::limit_i32(true)
    );
    for a in [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX] {
        for b in [i32::MIN, i32::MIN + 1, -1, 0, 1, i32::MAX - 1, i32::MAX] {
            println!(
                "i32 {a} {b} {} {}",
                sample::exceeds_i32(a, b),
                sample::largest_i32(a, b)
            );
        }
    }
    println!(
        "limits_i64 {} {}",
        sample::limit_i64(false),
        sample::limit_i64(true)
    );
    for a in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
        for b in [i64::MIN, i64::MIN + 1, -1, 0, 1, i64::MAX - 1, i64::MAX] {
            println!(
                "i64 {a} {b} {} {}",
                sample::exceeds_i64(a, b),
                sample::largest_i64(a, b)
            );
        }
    }
    println!(
        "limits_isize {} {}",
        sample::limit_isize(false),
        sample::limit_isize(true)
    );
    for a in [
        isize::MIN,
        isize::MIN + 1,
        -1,
        0,
        1,
        isize::MAX - 1,
        isize::MAX,
    ] {
        for b in [
            isize::MIN,
            isize::MIN + 1,
            -1,
            0,
            1,
            isize::MAX - 1,
            isize::MAX,
        ] {
            println!(
                "isize {a} {b} {} {}",
                sample::exceeds_isize(a, b),
                sample::largest_isize(a, b)
            );
        }
    }
    println!(
        "limits_u8 {} {}",
        sample::limit_u8(false),
        sample::limit_u8(true)
    );
    for a in [0, 1, u8::MAX - 1, u8::MAX] {
        for b in [0, 1, u8::MAX - 1, u8::MAX] {
            println!(
                "u8 {a} {b} {} {}",
                sample::exceeds_u8(a, b),
                sample::largest_u8(a, b)
            );
        }
    }
    println!(
        "limits_u16 {} {}",
        sample::limit_u16(false),
        sample::limit_u16(true)
    );
    for a in [0, 1, u16::MAX - 1, u16::MAX] {
        for b in [0, 1, u16::MAX - 1, u16::MAX] {
            println!(
                "u16 {a} {b} {} {}",
                sample::exceeds_u16(a, b),
                sample::largest_u16(a, b)
            );
        }
    }
    println!(
        "limits_u32 {} {}",
        sample::limit_u32(false),
        sample::limit_u32(true)
    );
    for a in [0, 1, u32::MAX - 1, u32::MAX] {
        for b in [0, 1, u32::MAX - 1, u32::MAX] {
            println!(
                "u32 {a} {b} {} {}",
                sample::exceeds_u32(a, b),
                sample::largest_u32(a, b)
            );
        }
    }
    println!(
        "limits_u64 {} {}",
        sample::limit_u64(false),
        sample::limit_u64(true)
    );
    for a in [0, 1, u64::MAX - 1, u64::MAX] {
        for b in [0, 1, u64::MAX - 1, u64::MAX] {
            println!(
                "u64 {a} {b} {} {}",
                sample::exceeds_u64(a, b),
                sample::largest_u64(a, b)
            );
        }
    }
    println!(
        "limits_usize {} {}",
        sample::limit_usize(false),
        sample::limit_usize(true)
    );
    for a in [0, 1, usize::MAX - 1, usize::MAX] {
        for b in [0, 1, usize::MAX - 1, usize::MAX] {
            println!(
                "usize {a} {b} {} {}",
                sample::exceeds_usize(a, b),
                sample::largest_usize(a, b)
            );
        }
    }
}
