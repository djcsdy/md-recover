use crate::lvm::metadata::node::MetadataNode;
use crate::lvm::metadata::parse::integer::Integer;
use crate::lvm::metadata::parse::section::entry;
use crate::lvm::metadata::parse::section::entry::SectionEntry;
use std::collections::HashMap;
use winnow::combinator::repeat;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::Parser;

#[derive(PartialEq, Clone, Debug)]
struct SectionBody {
    nodes: HashMap<String, MetadataNode>,
}

impl Accumulate<(String, SectionEntry)> for SectionBody {
    fn initial(capacity: Option<usize>) -> Self {
        Self {
            nodes: match capacity {
                Some(capacity) => HashMap::with_capacity(capacity),
                None => HashMap::new(),
            },
        }
    }

    fn accumulate(&mut self, (key, value): (String, SectionEntry)) {
        let entry = self.nodes.entry(key).or_insert(MetadataNode::empty());
        match value {
            SectionEntry::Section(section) => {
                entry.section.get_or_insert(section);
            }
            SectionEntry::Array(array) => {
                entry.array.get_or_insert(array);
            }
        }
    }
}

pub fn section_body<Input, Error>(input: &mut Input) -> Result<HashMap<String, MetadataNode>, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer> + ParseSlice<f64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    repeat(0.., entry::section_entry)
        .parse_next(input)
        .map(|body: SectionBody| body.nodes)
}

#[cfg(test)]
mod test {
    use crate::lvm::metadata::node::MetadataNode;
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn duplicate_value() -> anyhow::Result<()> {
        assert_eq!(
            super::section_body::<_, ContextError>
                .parse("a=1\na=2")
                .map_err(anyhow::Error::msg)?,
            [("a".to_owned(), 1.into())].into()
        );

        Ok(())
    }

    #[test]
    fn duplicate_section() -> anyhow::Result<()> {
        assert_eq!(
            super::section_body::<_, ContextError>
                .parse("a {\nb=1\n}\n a { c = 2 }")
                .map_err(anyhow::Error::msg)?,
            [("a".to_owned(), [("b".to_owned(), 1.into())].into())].into()
        );

        Ok(())
    }

    #[test]
    fn section_and_value_with_same_name() -> anyhow::Result<()> {
        assert_eq!(
            super::section_body::<_, ContextError>
                .parse("contents=\"a\"\ncontents {\ndevice=\"/dev/sda2\"\n}\n")
                .map_err(anyhow::Error::msg)?,
            [(
                "contents".to_owned(),
                MetadataNode {
                    section: Some([("device".to_owned(), "/dev/sda2".into())].into()),
                    array: Some(vec!["a".into()]),
                }
            )]
            .into()
        );

        Ok(())
    }
}
