use std::f64::consts::PI;

fn is_half_a_turn(a: f64) -> bool {
    match a {
        PI => true,
        _ => false,
    }
}
