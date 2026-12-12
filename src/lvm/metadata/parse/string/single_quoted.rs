use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::combinator::{delimited, repeat};
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

pub fn single_quoted_string<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    lexeme(delimited(
        '\'',
        repeat(0.., none_of(('\'', '\0')).map(AsChar::as_char)),
        '\'',
    ))
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn single_quoted_string() -> anyhow::Result<()> {
        assert_eq!(
            super::single_quoted_string::<_, ContextError, String>
                .parse("''\n")
                .map_err(anyhow::Error::msg)?,
            ""
        );

        assert_eq!(
            super::single_quoted_string::<_, ContextError, String>
                .parse("'hello' ")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::single_quoted_string::<_, ContextError, String>
                .parse(r#"'\\ \" \a \ \n '"#)
                .map_err(anyhow::Error::msg)?,
            r#"\\ \" \a \ \n "#
        );

        assert!(super::single_quoted_string::<_, ContextError, String>
            .parse(r#"'don\'t'"#)
            .is_err());

        assert!(super::single_quoted_string::<_, ContextError, String>
            .parse("a'hello'")
            .is_err());

        assert!(super::single_quoted_string::<_, ContextError, String>
            .parse("'hello'a")
            .is_err());

        assert!(super::single_quoted_string::<_, ContextError, String>
            .parse("'hello\0'")
            .is_err());

        Ok(())
    }
}
