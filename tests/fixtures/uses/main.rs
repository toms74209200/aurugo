#[path = "sample.rs"]
mod sample;

use sample::*;

fn main() {
    println!("{} {}", squared_sum(2u8, 3), squared_sum(-4i32, 1));
    println!("{}", choice::both());
    for farm in farms() {
        println!("numbers {}", numbers(&farm));
        for volume in volumes(&farm) {
            println!("volume {volume}");
        }
    }
}
