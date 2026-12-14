use crate::lvm::metadata::parse::lexeme::lexeme;
use winnow::ascii::oct_digit1;
use winnow::combinator::opt;
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::one_of;
use winnow::Parser;

pub struct Octal(i64);

impl ParseSlice<Octal> for &[u8] {
    fn parse_slice(&self) -> Option<Octal> {
        Some(Octal(
            i64::from_str_radix(&str::from_utf8(self).ok()?, 8).ok()?,
        ))
    }
}

impl ParseSlice<Octal> for &str {
    fn parse_slice(&self) -> Option<Octal> {
        Some(Octal(i64::from_str_radix(self, 8).ok()?))
    }
}

pub fn octal_integer<Input, Error>(input: &mut Input) -> Result<i64, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Octal>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    lexeme((opt(one_of(('+', '-'))), '0', oct_digit1.void()).take())
        .parse_to()
        .map(|octal: Octal| octal.0)
        .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn integer() -> anyhow::Result<()> {
        assert_eq!(
            super::octal_integer::<_, ContextError>
                .parse("00 ")
                .map_err(anyhow::Error::msg)?,
            0
        );

        assert_eq!(
            super::octal_integer::<_, ContextError>
                .parse("012 ")
                .map_err(anyhow::Error::msg)?,
            10
        );

        assert_eq!(
            super::octal_integer::<_, ContextError>
                .parse("+034 ")
                .map_err(anyhow::Error::msg)?,
            28
        );

        assert_eq!(
            super::octal_integer::<_, ContextError>
                .parse("-010 ")
                .map_err(anyhow::Error::msg)?,
            -8
        );

        assert!(super::octal_integer::<_, ContextError>.parse("0").is_err());

        assert!(super::octal_integer::<_, ContextError>.parse("12").is_err());

        assert!(super::octal_integer::<_, ContextError>
            .parse("+12")
            .is_err());

        assert!(super::octal_integer::<_, ContextError>
            .parse("-12")
            .is_err());

        assert!(super::octal_integer::<_, ContextError>
            .parse("_012")
            .is_err());

        assert!(super::octal_integer::<_, ContextError>
            .parse("012a")
            .is_err());

        Ok(())
    }
}
