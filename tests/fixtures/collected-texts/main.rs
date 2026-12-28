mod sample;

use sample::{asked, decoded, edges, extended, line_of, of_chars, of_parts, repeated};

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| text.to_string()).collect()
}

fn main() {
    for text in ["the quick  fox", "", "é a\u{10348}"] {
        let line = line_of(text);
        println!("{} / {}", line.title, line.initials);
        of_chars(text);
    }
    println!(
        "{}",
        of_parts(&["a\nb", " c\t", "", "d\r\ne"], owned(&["x", "", "yz"]))
    );
    println!("{}", of_parts(&[], owned(&[])));
    for count in [0, 1, 5] {
        println!("{}", repeated(count));
    }
    edges();
    asked(&['a', 'b'], &['w', 'x', 'y', 'z', 'v']);
    asked(&[], &['w']);
    asked(&['a'], &[]);
    for codes in [&[104, 105][..], &[104, 200, 105, 201, 106], &[33], &[]] {
        match decoded(codes) {
            Ok(text) => println!("{text}"),
            Err(error) => println!("error: {error}"),
        }
    }
    println!(
        "{}",
        extended("s".to_string(), vec!['a', 'é'], owned(&["1b", "", "c2d"]))
    );
    println!("{}", extended(String::new(), vec![], vec![]));
}
