use crate::lvm::metadata::parse::lexeme::lexeme;
use crate::lvm::metadata::parse::whitespace::WHITESPACE;
use winnow::combinator::repeat;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

fn bare_string_first_char<Input, Error>(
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
        '0'..='9',
        ('+', '-'),
    ))
    .parse_next(input)
}

pub fn bare_string_char<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Token, Error>
where
    Input: StreamIsPartial + Stream,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    none_of(('\0', WHITESPACE, ('#', '=', '{', '}'))).parse_next(input)
}

pub fn bare_string<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Output>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    lexeme(
        (
            bare_string_first_char,
            repeat::<_, _, (), _, _>(0.., bare_string_char),
        )
            .take(),
    )
    .parse_to()
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn bare_string() -> anyhow::Result<()> {
        assert_eq!(
            super::bare_string::<_, ContextError, String>
                .parse("vg_name ")
                .map_err(anyhow::Error::msg)?,
            "vg_name"
        );

        assert_eq!(
            super::bare_string::<_, ContextError, String>
                .parse("abc-1234")
                .map_err(anyhow::Error::msg)?,
            "abc-1234"
        );

        assert!(super::bare_string::<_, ContextError, String>
            .parse("1234-abc")
            .is_err());

        assert!(super::bare_string::<_, ContextError, String>
            .parse("#abc")
            .is_err());

        assert!(super::bare_string::<_, ContextError, String>
            .parse("-abc")
            .is_err());

        assert!(super::bare_string::<_, ContextError, String>
            .parse("\0abc")
            .is_err());

        assert!(super::bare_string::<_, ContextError, String>
            .parse("abc\0")
            .is_err());

        Ok(())
    }
}
