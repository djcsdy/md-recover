use crate::lvm::metadata::parse::lexeme::*;
use crate::lvm::metadata::parse::string::bare_string_char;
use crate::lvm::metadata::parse::whitespace::WHITESPACE;
use winnow::combinator::{peek, preceded, repeat};
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

fn identifier_first_char<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Token, Error>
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

fn identifier_char<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Token, Error>
where
    Input: StreamIsPartial + Stream,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    bare_string_char.parse_next(input)
}

pub fn identifier<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Output>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    lexeme(preceded(
        peek(identifier_first_char),
        repeat(0.., identifier_char.map(AsChar::as_char)),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn identifier() -> anyhow::Result<()> {
        assert_eq!(
            super::identifier::<_, ContextError, String>
                .parse("vg_name ")
                .map_err(anyhow::Error::msg)?,
            "vg_name"
        );

        assert_eq!(
            super::identifier::<_, ContextError, String>
                .parse("abc-1234")
                .map_err(anyhow::Error::msg)?,
            "abc-1234"
        );

        assert_eq!(
            super::identifier::<_, ContextError, String>
                .parse("1234-abc")
                .map_err(anyhow::Error::msg)?,
            "1234-abc"
        );

        assert_eq!(
            super::identifier::<_, ContextError, String>
                .parse("-abc")
                .map_err(anyhow::Error::msg)?,
            "-abc"
        );

        assert!(super::identifier::<_, ContextError, String>
            .parse("#abc")
            .is_err());

        assert!(super::identifier::<_, ContextError, String>
            .parse("\0abc")
            .is_err());

        assert!(super::identifier::<_, ContextError, String>
            .parse("abc\0")
            .is_err());

        Ok(())
    }
}
