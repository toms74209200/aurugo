mod sample;

fn main() {
    let texts = ["", "a", "é値", "e\u{301}", "abcdefgh", "%d\n"];
    for text in texts {
        for number in [0, -7, 7, 1234567] {
            show("plain", &sample::plain(text, number.into(), number > 0));
            println!("texts [{}]", sample::texts(text, number > 0));
            sample::printed(text, number);
            sample::printed_to_stderr(text, number);
            for width in [0, 1, 3, 12] {
                println!("widths [{}]", sample::widths(text, number, width));
            }
        }
        for count in [0, 1, 255] {
            show("arguments", &sample::arguments(text, count));
        }
    }
    println!("numbers [{}]", sample::numbers(0, 0));
    println!("numbers [{}]", sample::numbers(-1, 12));
    println!("numbers [{}]", sample::numbers(i32::MIN, u64::MAX));
    println!("widths [{}]", sample::widths("a", -1, 65534).len());
    show("order", &sample::order(&[8, 9]));
    show("order_of_operands", &sample::order_of_operands(4, 5));
    println!("text_after_a_condition {}", sample::text_after_a_condition(true));
    println!("text_after_a_condition {}", sample::text_after_a_condition(false));
    show("known_later", &sample::known_later(true));
    show("known_later", &sample::known_later(false));
    println!("added [{}]", sample::added(&["a".to_string(), "é".to_string()]));
    println!("over_lines [{}]", sample::over_lines(1));
    println!("fmt [{}]", sample::fmt(1, 2));
    println!("joined_literals [{}]", sample::joined_literals());
}

fn show(what: &str, texts: &[String]) {
    for text in texts {
        println!("{what} [{text}]");
    }
}
