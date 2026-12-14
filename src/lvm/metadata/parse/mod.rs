use crate::lvm::metadata::parse::integer::Integer;
use crate::lvm::metadata::parse::section::*;
use crate::lvm::metadata::parse::trivia::trivia;
use crate::lvm::metadata::Metadata;
use winnow::combinator::{delimited, opt};
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, ParseSlice, Stream, StreamIsPartial};
use winnow::token::rest;
use winnow::Parser;

mod array;
mod comment;
mod float;
mod identifier;
mod integer;
mod lexeme;
mod section;
mod string;
mod trivia;
mod value;
mod whitespace;

pub fn metadata<Input, Error>(input: &mut Input) -> Result<Metadata, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Slice: ParseSlice<Integer> + ParseSlice<f64>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    delimited(trivia, section_body, opt(('\0', rest)))
        .parse_next(input)
        .map(|root| Metadata { root })
}

#[cfg(test)]
mod test {
    use crate::lvm::metadata::Metadata;
    use std::collections::HashMap;
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn metadata() -> anyhow::Result<()> {
        assert_eq!(
            super::metadata::<_, ContextError>
                .parse(concat!(
                    "# comment\n",
                    "vg_name {\n",
                    "    seqno = 12 # comment\n",
                    "    extent_size = 8192\n",
                    "    \n",
                    "    physical_volumes#comment\n",
                    "    {\n",
                    "        pv0 {\n",
                    "            device = \"/dev/sda2\"",
                    "            status = [\"ALLOCATABLE\"]\n",
                    "            pe_start = 2048\n",
                    "            pe_count = 123456\n",
                    "        }#comment\n",
                    "    }\n",
                    "}\n",
                ))
                .map_err(anyhow::Error::msg)?,
            Metadata {
                root: HashMap::from([(
                    "vg_name".to_owned(),
                    [
                        ("seqno".to_owned(), 12.into()),
                        ("extent_size".to_owned(), 8192.into()),
                        (
                            "physical_volumes".to_owned(),
                            [(
                                "pv0".to_owned(),
                                [
                                    ("device".to_owned(), "/dev/sda2".into()),
                                    ("status".to_owned(), vec!["ALLOCATABLE".into()].into()),
                                    ("pe_start".to_owned(), 2048.into()),
                                    ("pe_count".to_owned(), 123456.into())
                                ]
                                .into()
                            )]
                            .into()
                        )
                    ]
                    .into()
                )])
            }
        );

        Ok(())
    }

    #[test]
    fn null_terminated() -> anyhow::Result<()> {
        assert_eq!(
            super::metadata::<_, ContextError>
                .parse(concat!("a=1\n", "\0\n", "b=2"))
                .map_err(anyhow::Error::msg)?,
            Metadata {
                root: [("a".to_owned(), 1.into())].into()
            }
        );

        Ok(())
    }
}
