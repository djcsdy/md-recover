use crate::lvm::metadata::parse::lexeme::lexeme;
use crate::lvm::metadata::parse::string::bare_string_char;
use crate::lvm::metadata::parse::whitespace::WHITESPACE;
use winnow::combinator::{peek, preceded, repeat};
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

fn bare_identifier_first_char<Input, Error>(
    input: &mut Input,
) -> Result<<Input as Stream>::Token, Error>
where
    Input: StreamIsPartial + Stream,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    none_of((
        '\0',
        WHITESPACE,
        '#',
        ('{', '}', '[', ']', ',', '=', '"', '\'', '.'),
    ))
    .parse_next(input)
}

fn bare_identifier_char<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Token, Error>
where
    Input: StreamIsPartial + Stream,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    bare_string_char.parse_next(input)
}

pub fn bare_identifier<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    lexeme(preceded(
        peek(bare_identifier_first_char),
        repeat(0.., bare_identifier_char.map(AsChar::as_char)),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn bare_identifier() -> anyhow::Result<()> {
        assert_eq!(
            super::bare_identifier::<_, ContextError, String>
                .parse("vg_name ")
                .map_err(anyhow::Error::msg)?,
            "vg_name"
        );

        assert_eq!(
            super::bare_identifier::<_, ContextError, String>
                .parse("abc-1234")
                .map_err(anyhow::Error::msg)?,
            "abc-1234"
        );

        assert_eq!(
            super::bare_identifier::<_, ContextError, String>
                .parse("1234-abc")
                .map_err(anyhow::Error::msg)?,
            "1234-abc"
        );

        assert_eq!(
            super::bare_identifier::<_, ContextError, String>
                .parse("-abc")
                .map_err(anyhow::Error::msg)?,
            "-abc"
        );

        assert!(super::bare_identifier::<_, ContextError, String>
            .parse("#abc")
            .is_err());

        assert!(super::bare_identifier::<_, ContextError, String>
            .parse("\0abc")
            .is_err());

        assert!(super::bare_identifier::<_, ContextError, String>
            .parse("abc\0")
            .is_err());

        Ok(())
    }
}
