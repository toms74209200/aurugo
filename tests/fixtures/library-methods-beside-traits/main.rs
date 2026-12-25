mod sample;

fn main() {
    for a in 0..4 {
        println!("cloned_by_the_library {}", sample::cloned_by_the_library(a));
        println!("cloned_by_the_trait {}", sample::cloned_by_the_trait(a));
        println!("converted_by_the_library {}", sample::converted_by_the_library(a));
        println!("converted_by_the_trait {}", sample::converted_by_the_trait(a));
    }
}
