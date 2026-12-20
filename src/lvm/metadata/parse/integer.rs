use std::num::IntErrorKind;
use winnow::ascii::digit1;
use winnow::combinator::{opt, preceded};

use crate::lvm::metadata::parse::lexeme::lexeme;
use crate::lvm::metadata::MetadataValue;
use winnow::error::{EmptyError, ParserError};
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::one_of;
use winnow::Parser;

#[derive(Eq, PartialEq, Clone, Debug)]
pub enum Integer {
    Value(i64),
    Overflow,
}

impl From<Integer> for MetadataValue {
    fn from(value: Integer) -> Self {
        match value {
            Integer::Value(value) => Self::Integer(value),
            Integer::Overflow => Self::IntegerOverflow,
        }
    }
}

impl From<i64> for Integer {
    fn from(value: i64) -> Self {
        Self::Value(value)
    }
}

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

        match i64::from_str_radix(self, radix) {
            Ok(value) => Some(Integer::Value(value)),
            Err(err) => match err.kind() {
                IntErrorKind::PosOverflow | IntErrorKind::NegOverflow => Some(Integer::Overflow),
                _ => None,
            },
        }
    }
}

pub fn integer<Input, Error>(input: &mut Input) -> Result<Integer, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    lexeme((opt(one_of(('+', '-'))), digit1.void()).take())
        .parse_to()
        .parse_next(input)
}

#[cfg(test)]
mod test {
    use crate::lvm::metadata::parse::integer::Integer;
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn integer() -> anyhow::Result<()> {
        assert_eq!(
            super::integer::<_, ContextError>
                .parse("0")
                .map_err(anyhow::Error::msg)?,
            0.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("12 ")
                .map_err(anyhow::Error::msg)?,
            12.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("+34 ")
                .map_err(anyhow::Error::msg)?,
            34.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("-10 ")
                .map_err(anyhow::Error::msg)?,
            (-10).into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("00 ")
                .map_err(anyhow::Error::msg)?,
            0.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("012 ")
                .map_err(anyhow::Error::msg)?,
            10.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("+034 ")
                .map_err(anyhow::Error::msg)?,
            28.into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("-010 ")
                .map_err(anyhow::Error::msg)?,
            (-8).into()
        );

        assert_eq!(
            super::integer::<_, ContextError>
                .parse("18446744073709551616")
                .map_err(anyhow::Error::msg)?,
            Integer::Overflow,
        );

        assert!(super::integer::<_, ContextError>.parse("_12").is_err());

        assert!(super::integer::<_, ContextError>.parse("12a").is_err());

        assert!(super::integer::<_, ContextError>.parse("_012").is_err());

        assert!(super::integer::<_, ContextError>.parse("012a").is_err());

        Ok(())
    }
}
