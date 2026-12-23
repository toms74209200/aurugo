pub fn escapes() -> &'static str {
    "\n\r\t\\\0\'\"\x01\x7F\u{e9}\u{1_F6_00}'"
}

pub fn invisible() -> &'static str {
    "\u{85}\u{a0}\u{ad}\u{200b}\u{2028}\u{feff}\u{e0001}\u{10FFFF}"
}

pub fn blank() -> &'static str {
    "a　b\u{3164}c\u{2800}d\u{34f}e\u{13441}f\u{1d159}"
}

pub fn joined_and_varied() -> &'static str {
    "❤️ 葛󠄀 👨‍👩‍👧 क्‍ष"
}

pub fn marks_and_directions() -> &'static str {
    "\u{301}a שלום \u{600}١٢"
}

pub fn outside_ascii() -> &'static str {
    "値 é e\u{301} नमस्ते 😀"
}

pub fn raw() -> &'static str {
    r"\n\"
}

pub fn raw_with_quotes() -> &'static str {
    r##"a "b" "# \u{41} `${c}`"##
}

pub fn many_lines() -> &'static str {
    "first
  second // no comment
	/* third"
}

pub fn joined_lines() -> &'static str {
    "first \
     second\

     third\\
fourth"
}

pub fn comment_marks() -> bool {
    let a = "/*";
    let b = "*/";
    let c = "//";
    a != b && b != c
}

pub fn variables(name: &str) -> String {
    let greeting: String = "hello".to_string();
    let borrowed: &str = &greeting;
    let copy: String = borrowed.to_string();
    let unused = name;
    let moved = copy;
    moved
}

pub fn owned(text: String) -> String {
    text
}

pub fn borrowed(text: &str) -> &str {
    text
}

pub fn as_str(text: &String) -> &str {
    text
}

pub fn passed(text: String) -> usize {
    let r = &text;
    borrowed(&text).len() + borrowed(r).len() + as_str(r).len() + owned(text).len()
}

pub fn longer(a: &str, b: &str) -> String {
    let longest = if a.len() < b.len() { b } else { a };
    let copy = longest.to_string();
    if longest.is_empty() { "nothing".to_string() } else { copy }
}

pub fn either_kind(first: bool, text: &String) -> usize {
    let a = if first { "literal" } else { text };
    let b = if first { text } else { "literal" };
    a.len() * 100 + b.len()
}

pub fn same(a: &str, b: String, c: &String) -> bool {
    a == a && a == b && b == a && a == c && c == a && b == b && c == c && &b == c && !(a != b)
}

pub fn before(a: &str, b: &str) -> bool {
    a < b
}

pub fn owned_order(a: String, b: String) -> u8 {
    let less = if a < b { 1 } else { 0 };
    let not_more = if a <= b { 2 } else { 0 };
    let more = if &a > &b { 4 } else { 0 };
    let not_less = if a.to_string() >= b.to_string() { 8 } else { 0 };
    less + not_more + more + not_less
}

pub fn chains(a: &str) -> bool {
    !a.to_string().to_string().is_empty() && a.len() == (&a.to_string()).len()
}

pub fn lengths_of_literals() -> usize {
    "値".len() * 10 + "".len() / 2 + r"\n".len() % 3
}

pub fn method_of_branches(a: &str, which: bool) -> usize {
    let length = if which { a } else { "other" }.len();
    let other = if which { a.to_string() } else { { "x" }.to_string() }.len() * 100;
    length + other
}

pub fn method_at_the_end(which: bool) -> String {
    if which { "yes" } else { "no" }.to_string()
}

pub fn go_words(len: &str, string: &str) -> usize {
    let uint = len.len();
    let len = string.len();
    let string = "string";
    {
        let len = len + uint;
        len + string.len()
    }
}

fn checked(text: &str, limit: usize) -> usize {
    text.len() - limit
}

fn double(a: u8) -> u8 {
    a * 2
}

fn describe(first: usize, second: bool, third: &str) -> usize {
    if second { first } else { third.len() }
}

pub fn order_of_arguments(a: &str, b: u8) -> usize {
    describe(
        checked(a, 3),
        a.is_empty(),
        if double(b) == 4 { "four" } else { a },
    )
}

pub fn order_of_comparison(a: &str, b: u8) -> bool {
    let text = "text".to_string();
    checked(a, 3) == { let limit = double(b); if limit == 4 { 1 } else { text.len() } }
}
