use crate::characters::{COMPOSED, LETTERS, RESPELLED, REWRITTEN};

#[derive(Debug, PartialEq)]
pub(crate) struct Spelling(String);

#[derive(Debug, PartialEq)]
pub(crate) struct NotInGo;

impl TryFrom<&str> for Spelling {
    type Error = NotInGo;

    fn try_from(word: &str) -> Result<Self, NotInGo> {
        let normal = match word.is_ascii() {
            true => word.to_string(),
            false => {
                let parts = REWRITTEN.into_iter();
                let parts = parts.fold(word.to_string(), |word, (written, normal)| {
                    word.replace(written, normal)
                });
                parts.chars().fold(String::new(), |mut before, next| {
                    let [respelled, normal] = RESPELLED.map(str::chars);
                    let known = respelled.zip(normal).find(|(other, _)| *other == next);
                    let next = known.map_or(next, |(_, normal)| normal);
                    let last = before.chars().next_back();
                    let next = match last.and_then(|last| composed(last, next)) {
                        Some(letter) => {
                            before.pop();
                            letter
                        }
                        None => next,
                    };
                    before.push(next);
                    before
                })
            }
        };
        let is_in_go = |c| {
            let [first, last] = LETTERS.map(str::chars);
            first.zip(last).any(|(first, last)| first <= c && c <= last)
        };
        let starts_with_digit = normal.starts_with(char::is_numeric);
        match !normal.is_empty() && !starts_with_digit && normal.chars().all(is_in_go) {
            true => Ok(Spelling(normal)),
            false => Err(NotInGo),
        }
    }
}

impl std::fmt::Display for Spelling {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn composed(letter: char, mark: char) -> Option<char> {
    match (u32::from(letter), u32::from(mark)) {
        (lead @ 0x1100..=0x1112, vowel @ 0x1161..=0x1175) => {
            char::from_u32(0xac00 + ((lead - 0x1100) * 21 + vowel - 0x1161) * 28)
        }
        (open @ 0xac00..=0xd7a3, tail @ 0x11a8..=0x11c2) if (open - 0xac00) % 28 == 0 => {
            char::from_u32(open + tail - 0x11a7)
        }
        _ => {
            let (_, pairs) = COMPOSED.into_iter().find(|(known, _)| *known == mark)?;
            let [letters, together] = pairs.map(str::chars);
            let known = letters.zip(together).find(|(known, _)| *known == letter);
            known.map(|(_, together)| together)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::ExportedName;

    #[test]
    fn when_spelling_with_letters_that_go_allows_then_returns_them_as_written() {
        for word in [
            "a_1",
            "_a",
            "値",
            "aé",
            "ß",
            "ǅ",
            "ー",
            "a٣",
            "ก",
            "𝐀",
            "ᄀ",
            "한\u{11ab}",
            "\u{16d68}",
        ] {
            let spelling = Spelling::try_from(word).unwrap();
            assert_eq!(spelling.to_string(), word);
        }
    }

    #[test]
    fn when_spelling_with_one_letter_in_parts_then_returns_the_letter() {
        let cases = [
            ("xe\u{301}y", "xéy"),
            ("か\u{3099}は\u{309a}", "がぱ"),
            ("e\u{323}\u{302}", "ệ"),
            ("e\u{302}\u{323}", "ệ"),
            ("ê\u{323}", "ệ"),
            ("\u{3b1}\u{345}\u{313}", "ᾀ"),
            ("l\u{304}\u{323}", "ḹ"),
            ("L\u{304}\u{323}", "Ḹ"),
            ("r\u{304}\u{323}", "ṝ"),
            ("R\u{304}\u{323}", "Ṝ"),
            ("e\u{340}", "è"),
            ("e\u{341}", "é"),
            ("\u{3b1}\u{343}", "ἀ"),
            ("i\u{344}", "ḯ"),
            ("\u{16d67}\u{16d67}", "\u{16d68}"),
            ("\u{16d63}\u{16d68}", "\u{16d6a}"),
            ("\u{16d69}\u{16d68}", "\u{16d6a}\u{16d67}"),
            ("\u{16d67}\u{16d68}", "\u{16d68}\u{16d67}"),
            ("\u{1112}\u{1161}\u{11ab}", "한"),
            ("하\u{11ab}", "한"),
            ("\u{1100}\u{1161}", "가"),
            ("\u{1112}\u{1175}\u{11c2}", "힣"),
        ];
        for (word, expected) in cases {
            let spelling = Spelling::try_from(word).unwrap();
            assert_eq!(spelling.to_string(), expected);
        }
    }

    #[test]
    fn when_spelling_with_character_that_means_another_then_returns_the_other() {
        let cases = [
            ("\u{212b}", "\u{c5}"),
            ("\u{2126}", "\u{3a9}"),
            ("\u{fa19}", "\u{795e}"),
            ("\u{212b}\u{301}", "\u{1fa}"),
        ];
        for (word, expected) in cases {
            let spelling = Spelling::try_from(word).unwrap();
            assert_eq!(spelling.to_string(), expected);
        }
    }

    #[test]
    fn when_spelling_with_text_that_go_does_not_allow_as_a_name_then_returns_error() {
        let cases = [
            "",
            "1",
            "٣",
            "की",
            "x\u{301}",
            "\u{399}\u{342}\u{313}",
            "\u{301}",
            "\u{958}",
            "〇",
            "Ⅷ",
            "a\u{b7}b",
            "a\u{19da}",
            "a\u{203f}b",
            "a\u{200e}",
        ];
        for word in cases {
            let spelling = Spelling::try_from(word);
            assert_eq!(spelling, Err(NotInGo), "{word}");
        }
    }

    #[test]
    fn when_exported_name_with_each_letter_that_has_an_upper_case_then_returns_letters_of_go() {
        let [first, last] = LETTERS.map(str::chars);
        let letters = first.zip(last).flat_map(|(first, last)| first..=last);
        let changed = letters.filter(|letter| !letter.to_uppercase().eq([*letter]));
        for letter in changed {
            let name = ExportedName::from(letter.to_string().as_str()).to_string();
            assert_eq!(
                Spelling::try_from(name.as_str()).map(|spelling| spelling.to_string()),
                Ok(name),
                "{letter}"
            );
        }
    }
}
