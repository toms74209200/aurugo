pub fn plain(text: &str, number: i64, truth: bool) -> Vec<String> {
    let owned = text.to_string();
    vec![
        format!(""),
        format!("100% {{}} \"\\\t"),
        format!("{text}"),
        format!("{owned}"),
        format!("{number}"),
        format!("{truth}"),
        format!("{}", &owned),
        format!("{text}: {number}, {truth}"),
        format!("%d{{{text}}}%{number}%%",),
        format!(r"\n{text}\{{"),
        format!(r#""{text}""#),
        format!("値 {text}\u{301}\x7e"),
        format!("\u{3000}{text}\u{fe0f}%\u{2800}{number}"),
        format!("{ }{0 }{truth }", owned),
        format!["{}", text],
        format! {"{}", text},
    ]
}

pub fn arguments(text: &str, count: u8) -> Vec<String> {
    let r#type = count / 2;
    let len = count == 0;
    vec![
        format!("{type} {len}"),
        format!("{} {}", count, text),
        format!("{1} {0} {1}", count, text),
        format!("{1} {} {0} {}", count, text),
        format!("{} {twice} {}", text, r#type, twice = count % 100 * 2),
        format!("{same} {} {count}", same = text),
        format!("{} {}", 1, -1i8),
        format!("{0}{0}", 18446744073709551615u64),
        format!("{} {} {}", "literal%s", true, if len { "none" } else { text }),
    ]
}

pub fn numbers(a: i32, b: u64) -> String {
    let padded = format!("{a:6}|{a:<6}|{a:>6}|{a:^6}|{a:*<6}|{a:é^7}|{a:->6}|{b:21}|{b:<21}|");
    padded + &format!("{a:06}|{a:<06}|{a:*^06}|{b:021}|{a:0}|{a:1}|{a:00}|{b:^21}|{0:3}|{0:03}", -5i8)
}

pub fn texts(a: &str, b: bool) -> String {
    let owned = a.to_string();
    let padded = format!("{a:6}|{a:<6}|{a:>6}|{a:^6}|{owned:*<6}|{a:値^7}|{a:->6}|{b:6}|{b:<6}|{b:>6}|");
    padded + &format!("{a:06}|{a:>06}|{a:*^06}|{b:06}|{b:^7}|{b:.>7}|{b:}<7}|{a:{<5}|{a:%>5}|{a:\"<5}|{a:\\<5}")
}

pub fn widths(text: &str, number: i32, width: usize) -> String {
    let same = &width;
    let first = format!("{text:width$}|{text:>width$}|{text:^same$}|{number:0width$}|{number:.<width$}|");
    let second = format!("{:1$}|{:>1$}|{:>w$}|{0:2$}|", text, width, number.to_string().len(), w = width + 1);
    first + &second + &format!("{:1$}|{0:0$}|{:00$}", 7, 3)
}

struct Counter {
    count: usize,
}

impl Counter {
    fn next(&mut self) -> usize {
        self.count += 1;
        println!("next {}", self.count);
        self.count
    }
}

pub fn order(numbers: &[u8]) -> Vec<String> {
    let mut counter = Counter { count: 0 };
    let mut a = 1;
    vec![
        format!("{} {}", counter.next(), counter.next()),
        format!("{1} {0}", counter.next(), counter.next()),
        format!("{0} {0} {1}", counter.next(), numbers[0]),
        format!("{:>1$} {}", counter.next(), counter.next()),
        format!("{a} {}", { a += 1; a }),
        format!("{} {}", a == 2, { a += 1; a }),
        format!("{} {}", numbers.len(), format!("{}!", counter.next())),
        format!("{}{}", counter.count + 0, { counter.count = 10; counter.next() }),
        format!("{} {}", if a > 2 { counter.next() } else { 0 }, numbers[1]),
    ]
}

fn traced(call: u8) -> u8 {
    println!("call {call}");
    call
}

fn joined(first: u8, second: String) -> String {
    format!("{first} {second}")
}

pub fn order_of_operands(number: u8, width: usize) -> Vec<String> {
    vec![
        joined(traced(1), format!("{1} {0}", traced(2), traced(3))),
        joined(traced(1), format!("{0:1$}", traced(2), width)),
        joined(traced(1), format!("{0} {0}", traced(2))),
        joined(traced(1), format!("{1} {0}", number, traced(2))),
    ]
}

pub fn text_after_a_condition(which: bool) -> bool {
    which && format!("{1} {0}", traced(1), traced(2)) == "2 1"
}

pub fn known_later(which: bool) -> Vec<String> {
    let mut last = None;
    let mut all = Vec::new();
    for turn in 0..3 {
        match last {
            Some(before) => all.push(format!("{before:>4}{}", before)),
            None => println!("none at {turn}"),
        }
        last = if which { Some("é") } else { None };
    }
    all
}

pub fn added(parts: &[String]) -> String {
    let mut text = String::new();
    for part in parts {
        text += &format!("{part};");
        text.push_str(&format!("{part:3}."));
    }
    text.clone() + &format!("{}", text.len()) + &text.len().to_string()
}

pub fn over_lines(a: u8) -> String {
    format!("first {a}
  second \
        {a} \
        {}
",
        a + 1)
}

pub fn fmt(os: u8, print: u8) -> String {
    println!("{os}");
    eprintln!("{print}");
    let main = format(os);
    format!("{main}{os}{print}")
}

fn format(println: u8) -> u8 {
    println
}

pub fn printed(text: &str, number: i32) {
    println!();
    println!("");
    println!("{text}");
    println!("{number}");
    println!("{} {}", number / 2, text);
    println!("50% of {text}");
    println!("50%d");
    println!("ends with a line\n");
    println!("{text:*^9}");
    println!("{number:5}|");
    print!("");
    print!("a{{}}");
    print!("{number}");
    print!("{} {}\n", text, number);
    print!("5%\n");
    println!("{}", format!("{text}%") + "\n");
    println! {"braces"};
    if number > 0 { println!("positive") } else { print!("not positive\n") }
    match number { 0 => println!("zero"), _ => {} }
}

pub fn printed_to_stderr(text: &str, number: i32) {
    eprintln!();
    eprintln!("a%");
    eprintln!("{text}");
    eprintln!("{}", number / 2);
    eprint!("{text:>5} ");
    eprint!("{number}");
    eprint!("\n");
    eprintln!("{number:<5}|{text}");
}

pub fn joined_literals() -> String {
    println!("{}", "x".to_string() + "\n");
    println!("{}", "5%".to_string() + "d");
    println!("{}", 'a'.to_string() + "%s");
    println!("{}", 10u8 as char);
    print!("{}", "5%".to_string() + "d\n");
    eprintln!("{}", "x".to_string() + "\n");
    eprint!("{}", "5%".to_string() + "d\n");
    format!("{}", "5%".to_string() + "d\n")
}
