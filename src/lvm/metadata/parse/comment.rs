use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::take_till;
use winnow::Parser;

pub fn comment<Input, Error>(input: &mut Input) -> Result<<Input as Stream>::Slice, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    '#'.parse_next(input)?;
    take_till(0.., ('\n', '\0')).parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn comment() -> anyhow::Result<()> {
        super::comment::<_, ContextError>
            .parse("#")
            .map_err(anyhow::Error::msg)?;

        super::comment::<_, ContextError>
            .parse("#comment")
            .map_err(anyhow::Error::msg)?;

        let mut input = "# comment # with embedded marker\nremaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\nremaining");

        let mut input = "# comment\0remaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\0remaining");

        let mut input = "# before\n\0remaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\n\0remaining");

        let mut input = "# before\0\nremaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\0\nremaining");

        let mut input = "# comment  \r\nremaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\nremaining");

        let mut input = "#\nremaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\nremaining");

        let mut input = "#\0remaining";
        super::comment::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\0remaining");

        Ok(())
    }

    #[test]
    fn comment_requires_marker() {
        assert!(super::comment::<_, ContextError>
            .parse("not a comment")
            .is_err());
    }
}
