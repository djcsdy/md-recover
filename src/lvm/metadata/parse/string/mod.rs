use crate::lvm::metadata::parse::lexeme::*;
use winnow::ascii::escaped;
use winnow::combinator::delimited;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::{any, none_of};
use winnow::Parser;

struct QuotedString<Output> {
    output: Output,
}

enum QuotedStringCharacter {
    Character(char),
    Escaped(char),
}

impl<Output> Accumulate<QuotedStringCharacter> for QuotedString<Output>
where
    Output: Accumulate<char>,
{
    fn initial(capacity: Option<usize>) -> Self {
        Self {
            output: Output::initial(capacity),
        }
    }

    fn accumulate(&mut self, acc: QuotedStringCharacter) {
        match acc {
            QuotedStringCharacter::Character(c)
            | QuotedStringCharacter::Escaped(c @ ('\\' | '"')) => {
                self.output.accumulate(c);
            }
            QuotedStringCharacter::Escaped(c) => {
                self.output.accumulate('\\');
                self.output.accumulate(c);
            }
        }
    }
}

pub fn quoted_string<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    lexeme(
        delimited(
            '"',
            escaped(
                none_of(('\\', '"'))
                    .map(AsChar::as_char)
                    .map(QuotedStringCharacter::Character),
                '\\',
                any.map(AsChar::as_char).map(QuotedStringCharacter::Escaped),
            ),
            '"',
        )
        .map(|quoted_string: QuotedString<Output>| quoted_string.output),
    )
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn quoted_string() -> anyhow::Result<()> {
        assert_eq!(
            super::quoted_string::<_, ContextError, String>
                .parse("\"\"\n")
                .map_err(anyhow::Error::msg)?,
            ""
        );

        assert_eq!(
            super::quoted_string::<_, ContextError, String>
                .parse("\"hello\"  ")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::quoted_string::<_, ContextError, String>
                .parse(r#""\\ \" \a \ \n ""#)
                .map_err(anyhow::Error::msg)?,
            r#"\ " \a \ \n "#
        );

        assert!(super::quoted_string::<_, ContextError, String>
            .parse("a\"hello\"")
            .is_err());

        assert!(super::quoted_string::<_, ContextError, String>
            .parse("\"hello\"a")
            .is_err());

        Ok(())
    }
}
