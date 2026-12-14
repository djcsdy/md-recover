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
        integer.map(MetadataValue::Integer),
        float.map(MetadataValue::Float),
        string.map(MetadataValue::String),
    ))
    .parse_next(input)
}
