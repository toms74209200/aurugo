fn count(turns: i32) -> i32 {
    println! {"{turns} turns"}
    (turns + 1) * 2
}

fn negative(turns: i32) -> i32 {
    println! {"{turns}"}
    -turns
}

fn last(turns: i32) -> String {
    if turns == 0 {
        println!["none"]
    }
    format! {"{turns}!"}
}

fn main() {
    println! {"started"}
    let mut turns = std::env::args().map(|_| 1).sum::<i32>() - 1;
    println!["{}", count(turns)];
    println! {"{}", negative(turns)}
    if turns > 1 {
        eprintln! {"{turns} left"}
        turns -= 1;
    } else {
        println! {"{}", vec! {turns, 7}[0]}
    }
    match turns {
        0 => println! {"zero"},
        _ => println! {"{}", last(turns)},
    }
}
