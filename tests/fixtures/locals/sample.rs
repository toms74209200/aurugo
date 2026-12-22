pub fn type_from_comparison(a: i64) -> bool {
    let limit = 9_223_372_036_854_775_807;
    let copy = limit;
    a == copy
}

pub fn type_from_argument(a: u64) -> bool {
    let highest = 18446744073709551615;
    same(highest, a)
}

fn same(a: u64, b: u64) -> bool {
    a == b
}

pub fn type_from_result(highest: bool) -> i8 {
    let low = -128;
    let high = 127;
    if highest { high } else { low }
}

pub fn type_from_other_local(a: u8) -> bool {
    let first = 255;
    let second = 255;
    let equal = first == second;
    let third = second == a;
    equal && third
}

pub fn shadow_in_branches(a: u8, inside: bool) -> u8 {
    let b = a;
    if inside {
        let a = 7;
        let b = a;
        if b < 8 {
            let a = 200;
            a
        } else {
            b
        }
    } else if a == 1 {
        let a = b == 1;
        let b = 9;
        if a { b } else { 10 }
    } else {
        b
    }
}

pub fn shadow_with_other_type(a: u8) -> bool {
    let a = a > 100;
    let a = !a;
    a
}

pub fn never_read(a: u8) -> u8 {
    let b: u16 = 65535;
    let c = b;
    if a == 0 {
        let d = a;
        a
    } else {
        let a = 3;
        a
    }
}

pub fn go_words(func: u8, range: u8, uint8: bool, Upper: bool) -> bool {
    let var = func == range;
    let r#type = uint8;
    let int = Upper;
    let bool = var || r#type;
    let _hidden = bool && int;
    _hidden
}
