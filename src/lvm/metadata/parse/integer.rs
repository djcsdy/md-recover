use winnow::ascii::digit1;
use winnow::combinator::{opt, preceded};

use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::error::{EmptyError, ParserError};
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::one_of;
use winnow::Parser;

pub struct Integer(i64);

impl ParseSlice<Integer> for &[u8] {
    fn parse_slice(&self) -> Option<Integer> {
        str::from_utf8(self).ok()?.parse_slice()
    }
}

impl ParseSlice<Integer> for &str {
    fn parse_slice(&self) -> Option<Integer> {
        let radix = match preceded(opt(one_of::<_, _, EmptyError>(('+', '-'))), opt('0'))
            .parse_next(&mut &**self)
            .ok()?
        {
            Some('0') => 8,
            _ => 10,
        };

        Some(Integer(i64::from_str_radix(self, radix).ok()?))
    }
}

pub fn integer<Input, Error>(input: &mut Input) -> Result<i64, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    lexeme((opt(one_of(('+', '-'))), digit1.void()).take())
        .parse_to()
        .map(|i: Integer| i.0)
        .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn integer() -> anyhow::Result<()> {
        assert_eq!(
            super::integer::<_, ContextError>
                .parse("0")
                .map_err(anyhow::Error::msg)?,
            0
        );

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

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("00 ")
                .map_err(anyhow::Error::msg)?,
            0
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("012 ")
                .map_err(anyhow::Error::msg)?,
            10
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("+034 ")
                .map_err(anyhow::Error::msg)?,
            28
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("-010 ")
                .map_err(anyhow::Error::msg)?,
            -8
        );

        assert!(super::integer::<_, ContextError>.parse("_12").is_err());

        assert!(super::integer::<_, ContextError>.parse("12a").is_err());

        assert!(super::integer::<_, ContextError>.parse("_012").is_err());

        assert!(super::integer::<_, ContextError>.parse("012a").is_err());

        Ok(())
    }
}
