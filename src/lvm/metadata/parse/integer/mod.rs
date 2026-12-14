mod decimal;
mod octal;

use decimal::*;

use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::Parser;

pub fn integer<Input, Error>(input: &mut Input) -> Result<i64, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<i64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    decimal_integer.parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn integer() -> anyhow::Result<()> {
        assert_eq!(
            super::integer::<_, ContextError>
                .parse("12 ")
                .map_err(anyhow::Error::msg)?,
            12
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("+34 ")
                .map_err(anyhow::Error::msg)?,
            34
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("-10 ")
                .map_err(anyhow::Error::msg)?,
            -10
        );

        Ok(())
    }
}
