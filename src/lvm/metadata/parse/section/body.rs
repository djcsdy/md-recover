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

    fn accumulate(&mut self, (path, value): (String, SectionEntry)) {
        Self::accumulate_internal(&mut self.nodes, (&path, value))
    }
}

impl SectionBody {
    fn accumulate_internal(
        nodes: &mut HashMap<String, MetadataNode>,
        (path, value): (&str, SectionEntry),
    ) {
        let path = path.trim_start_matches('/');
        let (key, rest) = path
            .split_once('/')
            .map(|(key, rest)| (key, Some(rest)))
            .unwrap_or((&path, None));

        let entry = nodes.entry(key.into()).or_insert(MetadataNode::empty());

        match (rest, value) {
            (Some(path), value) => {
                Self::accumulate_internal(
                    entry.section.get_or_insert(HashMap::new()),
                    (path, value),
                );
            }
            (None, SectionEntry::Section(new_section)) => match entry.section {
                Some(ref mut existing_section) => {
                    for (path, value) in new_section {
                        if let Some(new_subsection) = value.section {
                            Self::accumulate_internal(
                                existing_section,
                                (&path, SectionEntry::Section(new_subsection)),
                            );
                        }
                        if let Some(new_array) = value.array {
                            Self::accumulate_internal(
                                existing_section,
                                (&path, SectionEntry::Array(new_array)),
                            )
                        }
                    }
                }
                None => {
                    entry.section.get_or_insert(new_section);
                }
            },
            (None, SectionEntry::Array(array)) => {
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
            [(
                "a".to_owned(),
                [("b".to_owned(), 1.into()), ("c".to_owned(), 2.into())].into()
            )]
            .into()
        );

        Ok(())
    }

    #[test]
    fn deep_duplication() -> anyhow::Result<()> {
        assert_eq!(
            super::section_body::<_, ContextError>
                .parse(concat!(
                    "a/b/c = 1\n",
                    "a/b/d = 2\n",
                    "a/k = 3\n",
                    "a {\n",
                    "    b/c = 4\n",
                    "    b/e = 5\n",
                    "    b {\n",
                    "        c = 6\n",
                    "        f = 7\n",
                    "        g = 8\n",
                    "        h = 9\n",
                    "        i = 10\n",
                    "    }\n",
                    "    b/c = 11\n",
                    "    b/g = 12\n",
                    "    b {\n",
                    "        h = 13\n",
                    "        j = 14\n",
                    "    }\n",
                    "    k = 15\n",
                    "    l = 16\n",
                    "    m = 17\n",
                    "}\n",
                    "a/b/c = 18\n",
                    "a/l = 19\n"
                ))
                .map_err(anyhow::Error::msg)?,
            [(
                "a".to_owned(),
                [
                    (
                        "b".to_owned(),
                        [
                            ("c".to_owned(), 1.into()),
                            ("d".to_owned(), 2.into()),
                            ("e".to_owned(), 5.into()),
                            ("f".to_owned(), 7.into()),
                            ("g".to_owned(), 8.into()),
                            ("h".to_owned(), 9.into()),
                            ("i".to_owned(), 10.into()),
                            ("j".to_owned(), 14.into()),
                        ]
                        .into()
                    ),
                    ("k".to_owned(), 3.into()),
                    ("l".to_owned(), 16.into()),
                    ("m".to_owned(), 17.into()),
                ]
                .into()
            )]
            .into()
        );

        Ok(())
    }

    #[test]
    fn leading_slashes() -> anyhow::Result<()> {
        assert_eq!(
            super::section_body::<_, ContextError>
                .parse(concat!(
                    "/a/b = 1\n",
                    "a//c = 2\n",
                    "//a//d = 3\n",
                    "a//e/ = 4\n"
                ))
                .map_err(anyhow::Error::msg)?,
            [(
                "a".to_owned(),
                [
                    ("b".to_owned(), 1.into()),
                    ("c".to_owned(), 2.into()),
                    ("d".to_owned(), 3.into()),
                    ("e".to_owned(), [("".to_owned(), 4.into())].into())
                ]
                .into()
            )]
            .into()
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
