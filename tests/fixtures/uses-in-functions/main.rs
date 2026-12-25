mod sample;

use sample::tools::Point;

fn main() {
    println!("before_its_line {}", sample::before_its_line());
    println!("over_the_function {}", sample::over_the_function());
    println!("over_a_parameter {}", sample::over_a_parameter(4));
    println!("under_a_local {}", sample::under_a_local());
    println!("in_a_message {}", sample::in_a_message(8));
    println!("of_another_use {}", sample::of_another_use());
    println!("of_its_own_name {}", sample::of_its_own_name());
    println!("of_everything {}", sample::of_everything(6));
    let (value, number) = sample::over_a_type_parameter(&String::from("text"));
    println!("over_a_type_parameter {value} {number}");
    println!("over_a_function_type {}", sample::over_a_function_type(|value| value + 3));
    for count in [3, 4] {
        println!("of_variants {}", sample::of_variants(count));
    }
    println!("of_traits {}", sample::of_traits(Point(5)));
    println!("of_a_module_inside {}", sample::of_a_module_inside());
    for count in 0..3 {
        println!("in_a_loop_or_a_closure {}", sample::in_a_loop_or_a_closure(count));
    }
    println!("of_the_library {}", sample::of_the_library("four"));
}
