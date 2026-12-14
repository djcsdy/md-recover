use crate::lvm::metadata::node::MetadataNode;
use crate::lvm::metadata::parse::array::array;
use crate::lvm::metadata::parse::identifier::identifier;
use crate::lvm::metadata::parse::integer::Integer;
use crate::lvm::metadata::parse::lexeme::lexeme;
use crate::lvm::metadata::parse::section::section;
use crate::lvm::metadata::parse::value::value;
use crate::lvm::metadata::MetadataValue;
use std::collections::HashMap;
use winnow::combinator::{alt, preceded};
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::Parser;

#[derive(PartialEq, Clone, Debug)]
pub enum SectionEntry {
    Section(HashMap<String, MetadataNode>),
    Array(Vec<MetadataValue>),
}

impl From<&str> for SectionEntry {
    fn from(value: &str) -> Self {
        Self::Array(vec![value.into()])
    }
}

impl From<i64> for SectionEntry {
    fn from(value: i64) -> Self {
        Self::Array(vec![value.into()])
    }
}

impl From<Vec<MetadataValue>> for SectionEntry {
    fn from(value: Vec<MetadataValue>) -> Self {
        Self::Array(value)
    }
}

impl From<HashMap<String, MetadataNode>> for SectionEntry {
    fn from(value: HashMap<String, MetadataNode>) -> Self {
        Self::Section(value)
    }
}

impl<const N: usize> From<[(String, MetadataNode); N]> for SectionEntry {
    fn from(value: [(String, MetadataNode); N]) -> Self {
        Self::Section(value.into())
    }
}

pub fn section_entry<Input, Error>(input: &mut Input) -> Result<(String, SectionEntry), Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer> + ParseSlice<f64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    (
        identifier,
        alt((
            section.map(SectionEntry::Section),
            preceded(lexeme('='), array).map(SectionEntry::Array),
            preceded(lexeme('='), value)
                .map(|value| vec![value])
                .map(SectionEntry::Array),
        )),
    )
        .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn section_entry() -> anyhow::Result<()> {
        assert_eq!(
            super::section_entry::<_, ContextError>
                .parse("seqno = 12\n")
                .map_err(anyhow::Error::msg)?,
            ("seqno".to_owned(), 12.into())
        );

        assert_eq!(
            super::section_entry::<_, ContextError>
                .parse("pv0 { \nid = \"a\" device = \"/dev/sda2\" }\n")
                .map_err(anyhow::Error::msg)?,
            (
                "pv0".to_owned(),
                [
                    ("id".to_owned(), "a".into()),
                    ("device".to_owned(), "/dev/sda2".into())
                ]
                .into()
            )
        );

        Ok(())
    }
}
