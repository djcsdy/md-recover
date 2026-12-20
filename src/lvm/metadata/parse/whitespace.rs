use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::take_while;
use winnow::Parser;

pub const WHITESPACE: (char, char, char, char, char, char) =
    (' ', '\x0c', '\n', '\r', '\t', '\x0b');

pub fn whitespace<Input, Error>(input: &mut Input) -> Result<(), Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    take_while(1.., WHITESPACE).void().parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn whitespace() -> anyhow::Result<()> {
        super::whitespace::<_, ContextError>
            .parse("   \t\n")
            .map_err(anyhow::Error::msg)?;

        assert!(super::whitespace::<_, ContextError>
            .parse("# comment\n# another comment\n")
            .is_err());

        assert!(super::whitespace::<_, ContextError>
            .parse("  # comment\n   \t\n# another\n")
            .is_err());

        let mut input = " text";
        super::whitespace::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "text");

        Ok(())
    }
}
