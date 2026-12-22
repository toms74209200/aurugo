pub fn exceeds_i8(a: i8, b: i8) -> bool {
    a > b
}

pub fn largest_i8(a: i8, b: i8) -> i8 {
    if a >= b { a } else { b }
}

pub fn limit_i8(highest: bool) -> i8 {
    if highest { 127i8 } else { -0x80 }
}

pub fn exceeds_i16(a: i16, b: i16) -> bool {
    a > b
}

pub fn largest_i16(a: i16, b: i16) -> i16 {
    if a >= b { a } else { b }
}

pub fn limit_i16(highest: bool) -> i16 {
    if highest { 0x7FFF } else { -32_768 }
}

pub fn exceeds_i32(a: i32, b: i32) -> bool {
    a > b
}

pub fn largest_i32(a: i32, b: i32) -> i32 {
    if a >= b { a } else { b }
}

pub fn limit_i32(highest: bool) -> i32 {
    if highest { 0o17777777777 } else { -2147483648 }
}

pub fn exceeds_i64(a: i64, b: i64) -> bool {
    a > b
}

pub fn largest_i64(a: i64, b: i64) -> i64 {
    if a >= b { a } else { b }
}

pub fn limit_i64(highest: bool) -> i64 {
    if highest {
        9_223_372_036_854_775_807
    } else {
        -9223372036854775808i64
    }
}

pub fn exceeds_isize(a: isize, b: isize) -> bool {
    a > b
}

pub fn largest_isize(a: isize, b: isize) -> isize {
    if a >= b { a } else { b }
}

pub fn limit_isize(highest: bool) -> isize {
    if highest {
        9223372036854775807isize
    } else {
        -0x8000_0000_0000_0000
    }
}

pub fn exceeds_u8(a: u8, b: u8) -> bool {
    a > b
}

pub fn largest_u8(a: u8, b: u8) -> u8 {
    if a >= b { a } else { b }
}

pub fn limit_u8(highest: bool) -> u8 {
    if highest { 0b1111_1111 } else { 0 }
}

pub fn exceeds_u16(a: u16, b: u16) -> bool {
    a > b
}

pub fn largest_u16(a: u16, b: u16) -> u16 {
    if a >= b { a } else { b }
}

pub fn limit_u16(highest: bool) -> u16 {
    if highest { 65535 } else { 0u16 }
}

pub fn exceeds_u32(a: u32, b: u32) -> bool {
    a > b
}

pub fn largest_u32(a: u32, b: u32) -> u32 {
    if a >= b { a } else { b }
}

pub fn limit_u32(highest: bool) -> u32 {
    if highest { 0xFFFF_FFFFu32 } else { 0 }
}

pub fn exceeds_u64(a: u64, b: u64) -> bool {
    a > b
}

pub fn largest_u64(a: u64, b: u64) -> u64 {
    if a >= b { a } else { b }
}

pub fn limit_u64(highest: bool) -> u64 {
    if highest { 18446744073709551615 } else { 0 }
}

pub fn exceeds_usize(a: usize, b: usize) -> bool {
    a > b
}

pub fn largest_usize(a: usize, b: usize) -> usize {
    if a >= b { a } else { b }
}

pub fn limit_usize(highest: bool) -> usize {
    if highest {
        0xFFFF_FFFF_FFFF_FFFFusize
    } else {
        0
    }
}
