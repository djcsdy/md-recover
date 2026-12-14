use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::ascii::{digit0, digit1};
use winnow::combinator::{alt, opt};
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::one_of;
use winnow::Parser;

pub fn float<Input, Error>(input: &mut Input) -> Result<f64, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<f64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    lexeme(
        (
            opt(one_of(('+', '-'))),
            alt(((digit1, '.', digit0), (digit0, '.', digit1))),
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
    fn float() -> anyhow::Result<()> {
        assert_eq!(
            super::float::<_, ContextError>
                .parse("0. ")
                .map_err(anyhow::Error::msg)?,
            0.0
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("41. ")
                .map_err(anyhow::Error::msg)?,
            41.0
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("+234. ")
                .map_err(anyhow::Error::msg)?,
            234.0
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("-87. ")
                .map_err(anyhow::Error::msg)?,
            -87.0
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse(".25 ")
                .map_err(anyhow::Error::msg)?,
            0.25
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("+.25 ")
                .map_err(anyhow::Error::msg)?,
            0.25
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("-.125 ")
                .map_err(anyhow::Error::msg)?,
            -0.125
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("51.625 ")
                .map_err(anyhow::Error::msg)?,
            51.625
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("+5.75 ")
                .map_err(anyhow::Error::msg)?,
            5.75
        );

        assert_eq!(
            super::float::<_, ContextError>
                .parse("-1.5 ")
                .map_err(anyhow::Error::msg)?,
            -1.5
        );

        assert!(super::float::<_, ContextError>.parse(".").is_err());

        assert!(super::float::<_, ContextError>.parse("1.5.5").is_err());

        Ok(())
    }
}
