mod sample;

use sample::{Count, InOrder, Index, Large, Long, Numbers, Offset, Plain, Short, Small, Tiny, Wide};

fn main() {
    for value in [Tiny::A, Tiny::B, Tiny::C, Tiny::D] {
        println!("Tiny {}", value.numbers());
    }
    println!("known {}", sample::known_tiny());
    for value in [Small::A, Small::B, Small::C, Small::D] {
        println!("Small {}", value.numbers());
    }
    println!("known {}", sample::known_small());
    for value in [Short::A, Short::B, Short::C, Short::D] {
        println!("Short {}", value.numbers());
    }
    println!("known {}", sample::known_short());
    for value in [Wide::A, Wide::B, Wide::C, Wide::D] {
        println!("Wide {}", value.numbers());
    }
    println!("known {}", sample::known_wide());
    for value in [Plain::A, Plain::B, Plain::C, Plain::D] {
        println!("Plain {}", value.numbers());
    }
    println!("known {}", sample::known_plain());
    for value in [Count::A, Count::B, Count::C, Count::D] {
        println!("Count {}", value.numbers());
    }
    println!("known {}", sample::known_count());
    for value in [Long::A, Long::B, Long::C, Long::D] {
        println!("Long {}", value.numbers());
    }
    println!("known {}", sample::known_long());
    for value in [Large::A, Large::B, Large::C, Large::D] {
        println!("Large {}", value.numbers());
    }
    println!("known {}", sample::known_large());
    for value in [Offset::A, Offset::B, Offset::C, Offset::D] {
        println!("Offset {}", value.numbers());
    }
    println!("known {}", sample::known_offset());
    for value in [Index::A, Index::B, Index::C, Index::D] {
        println!("Index {}", value.numbers());
    }
    println!("known {}", sample::known_index());
    for value in [InOrder::First, InOrder::Second(), InOrder::Third {}] {
        println!("in_order {}", sample::order_of(value));
    }
    for index in 0..4 {
        let small = sample::small_of(index);
        println!("calculated {} {}", sample::calculated(small, Tiny::A), sample::calculated(small, Tiny::B));
        println!("is_last {}", sample::is_last(small, &Small::A));
    }
    println!("listed {}", sample::listed(&[7, 8], Small::A));
}
