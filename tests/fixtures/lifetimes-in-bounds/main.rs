mod sample;

use sample::{Choice, Kept, Line, Source, Unit};

fn main() {
    let line = Line { text: "a line" };
    let kept = Kept { of: line.clone(), before: "before it" };
    println!("{} {}", kept.longer(), kept.length());
    println!("{}", kept.beside(&Line { text: "other" }).join("|"));
    println!("{}", Kept { of: Unit::Second, before: "" }.longer());
    println!("{}", Choice::Of(line.clone()).text());
    println!("{}", Choice::<Line>::Plain("text").text());
    println!("{} {}", sample::text_of(&line), sample::text_of(&Unit::First));
    println!("{}", sample::both(line.clone(), Line { text: "second" }).join("|"));
    println!("{}", sample::joined_length(&line, "with"));
    println!("{} {}", sample::length(&line), sample::length(&Unit::First));
    println!("{}", sample::any_length(&line));
    println!("{} {}", sample::repeated(&line, "with"), sample::repeated_by_any(&line));
    println!("{}", sample::changed(&line, |line| line.text));
    println!("{}", sample::by_path(&kept, &line).join("|"));
    println!("{}", sample::of_dyn(&line, Box::new(line.clone())));
}
