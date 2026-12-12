use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::ascii::escaped;
use winnow::combinator::delimited;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

struct DoubleQuotedString<Output> {
    output: Output,
}

enum DoubleQuotedStringCharacter {
    Character(char),
    Escaped(char),
}

impl<Output> Accumulate<DoubleQuotedStringCharacter> for DoubleQuotedString<Output>
where
    Output: Accumulate<char>,
{
    fn initial(capacity: Option<usize>) -> Self {
        Self {
            output: Output::initial(capacity),
        }
    }

    fn accumulate(&mut self, acc: DoubleQuotedStringCharacter) {
        match acc {
            DoubleQuotedStringCharacter::Character(c)
            | DoubleQuotedStringCharacter::Escaped(c @ ('\\' | '"')) => {
                self.output.accumulate(c);
            }
            DoubleQuotedStringCharacter::Escaped(c) => {
                self.output.accumulate('\\');
                self.output.accumulate(c);
            }
        }
    }
}

pub fn double_quoted_string<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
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
                none_of(('\\', '"', '\0'))
                    .map(AsChar::as_char)
                    .map(DoubleQuotedStringCharacter::Character),
                '\\',
                none_of('\0')
                    .map(AsChar::as_char)
                    .map(DoubleQuotedStringCharacter::Escaped),
            ),
            '"',
        )
        .map(|quoted_string: DoubleQuotedString<Output>| quoted_string.output),
    )
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn double_quoted_string() -> anyhow::Result<()> {
        assert_eq!(
            super::double_quoted_string::<_, ContextError, String>
                .parse("\"\"\n")
                .map_err(anyhow::Error::msg)?,
            ""
        );

        assert_eq!(
            super::double_quoted_string::<_, ContextError, String>
                .parse("\"hello\"  ")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::double_quoted_string::<_, ContextError, String>
                .parse(r#""\\ \" \a \ \n ""#)
                .map_err(anyhow::Error::msg)?,
            r#"\ " \a \ \n "#
        );

        assert!(super::double_quoted_string::<_, ContextError, String>
            .parse("a\"hello\"")
            .is_err());

        assert!(super::double_quoted_string::<_, ContextError, String>
            .parse("\"hello\"a")
            .is_err());

        assert!(super::double_quoted_string::<_, ContextError, String>
            .parse("\"hello\0\"")
            .is_err());

        Ok(())
    }
}
