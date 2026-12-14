mod bare;
mod double_quoted;
mod single_quoted;

pub use bare::bare_string_char;
use bare::*;
use double_quoted::*;
use single_quoted::*;

use winnow::combinator::alt;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::Parser;

pub fn string<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Output>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    alt((double_quoted_string, single_quoted_string, bare_string)).parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn string() -> anyhow::Result<()> {
        assert_eq!(
            super::string::<_, ContextError, String>
                .parse("\"hello\"")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::string::<_, ContextError, String>
                .parse("'hello'")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::string::<_, ContextError, String>
                .parse("hello")
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        assert_eq!(
            super::string::<_, ContextError, String>
                .parse(b"'hello'".as_slice())
                .map_err(anyhow::Error::msg)?,
            "hello"
        );

        Ok(())
    }
}
