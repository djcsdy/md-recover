use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::ascii::digit1;
use winnow::combinator::{alt, opt, peek, preceded};
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::{none_of, one_of};
use winnow::Parser;

pub fn decimal_integer<Input, Error>(input: &mut Input) -> Result<i64, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<i64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    lexeme(
        (
            opt(one_of(('+', '-'))),
            alt(('0'.void(), preceded(peek(none_of('0')), digit1).void())),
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
    fn integer() -> anyhow::Result<()> {
        assert_eq!(
            super::decimal_integer::<_, ContextError>
                .parse("0")
                .map_err(anyhow::Error::msg)?,
            0
        );

        assert_eq!(
            super::decimal_integer::<_, ContextError>
                .parse("12 ")
                .map_err(anyhow::Error::msg)?,
            12
        );

        assert_eq!(
            super::decimal_integer::<_, ContextError>
                .parse("+34 ")
                .map_err(anyhow::Error::msg)?,
            34
        );

        assert_eq!(
            super::decimal_integer::<_, ContextError>
                .parse("-10 ")
                .map_err(anyhow::Error::msg)?,
            -10
        );

        assert!(super::decimal_integer::<_, ContextError>
            .parse("012") // octal
            .is_err());

        assert!(super::decimal_integer::<_, ContextError>
            .parse("+012") // octal
            .is_err());

        assert!(super::decimal_integer::<_, ContextError>
            .parse("-012") // octal
            .is_err());

        assert!(super::decimal_integer::<_, ContextError>
            .parse("_12")
            .is_err());

        assert!(super::decimal_integer::<_, ContextError>
            .parse("12a")
            .is_err());

        Ok(())
    }
}
