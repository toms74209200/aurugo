#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Input<'a> {
    rest: &'a str,
    line: usize,
}

impl<'a> Input<'a> {
    pub(crate) fn new(source: &'a str) -> Self {
        let start = Input {
            rest: source,
            line: 1,
        };
        start.skip_trivia()
    }

    pub(crate) fn text(&self) -> &'a str {
        self.rest
    }

    pub(crate) fn line(&self) -> usize {
        self.line
    }

    pub(crate) fn split_token(self, length: usize) -> (&'a str, Self) {
        let (token, rest) = self.rest.split_at(length);
        let after = Input {
            rest,
            line: self.line,
        };
        (token, after.skip_trivia())
    }

    fn skip_trivia(self) -> Self {
        let mut rest = self.rest;
        loop {
            let trimmed = rest.trim_start();
            rest = if trimmed.starts_with("//") {
                trimmed.find('\n').map_or("", |end| &trimmed[end..])
            } else if let Some(comment) = trimmed.strip_prefix("/*") {
                after_block_comment(comment)
            } else {
                let skipped = &self.rest[..self.rest.len() - trimmed.len()];
                let line = self.line + skipped.matches('\n').count();
                return Input {
                    rest: trimmed,
                    line,
                };
            };
        }
    }
}

fn after_block_comment(comment: &str) -> &str {
    let open = std::iter::successors(Some((comment, 1_usize)), |&(rest, depth)| {
        let end = rest.find("*/")?;
        match rest.find("/*") {
            Some(start) if start < end => Some((&rest[start + 2..], depth + 1)),
            _ => Some((&rest[end + 2..], depth - 1)),
        }
    });
    open.into_iter()
        .find(|&(_, depth)| depth == 0)
        .map_or("", |(rest, _)| rest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_new_with_trivia_then_returns_first_token_at_its_line() {
        let cases = [
            ("a", "a", 1),
            ("\n\n  a", "a", 3),
            ("/// doc\n// b\na", "a", 3),
            ("/* x /* \n y */ */ a", "a", 2),
            ("/**/a", "a", 1),
            ("// end", "", 1),
            ("/* open", "", 1),
        ];
        for (source, text, line) in cases {
            let input = Input::new(source);
            assert_eq!((input.text(), input.line()), (text, line), "{source}");
        }
    }

    #[test]
    fn when_split_token_with_length_then_returns_token_with_next_position() {
        let (token, rest) = Input::new("ab /* c */\nd").split_token(2);
        assert_eq!((token, rest.text(), rest.line()), ("ab", "d", 2));
    }
}
