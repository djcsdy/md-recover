use crate::lvm::metadata::parse::float::float;
use crate::lvm::metadata::parse::integer::*;
use crate::lvm::metadata::parse::string::*;
use crate::lvm::metadata::MetadataValue;
use winnow::combinator::alt;
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::Parser;

pub fn value<Input, Error>(input: &mut Input) -> Result<MetadataValue, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer> + ParseSlice<f64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    alt((
        float.map(MetadataValue::Float),
        integer.map(MetadataValue::Integer),
        string.map(MetadataValue::String),
    ))
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn value() -> anyhow::Result<()> {
        assert_eq!(
            super::value::<_, ContextError>
                .parse("10 ")
                .map_err(anyhow::Error::msg)?,
            10.into()
        );
        assert_eq!(
            super::value::<_, ContextError>
                .parse("10.25 ")
                .map_err(anyhow::Error::msg)?,
            10.25.into()
        );
        assert_eq!(
            super::value::<_, ContextError>
                .parse("hello ")
                .map_err(anyhow::Error::msg)?,
            "hello".into()
        );

        Ok(())
    }
}
