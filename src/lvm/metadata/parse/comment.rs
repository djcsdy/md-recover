use winnow::combinator::repeat;
use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::token::none_of;
use winnow::Parser;

pub fn comment<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<<Input as Stream>::Token>,
    Error: ParserError<Input>,
{
    '#'.parse_next(input)?;
    repeat(0.., none_of(('\n', '\0'))).parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn comment() -> anyhow::Result<()> {
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse("#")
                .map_err(anyhow::Error::msg)?,
            ""
        );

        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse("#comment")
                .map_err(anyhow::Error::msg)?,
            "comment"
        );

        let mut input = "# comment # with embedded marker\nremaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            " comment # with embedded marker"
        );
        assert_eq!(input, "\nremaining");

        let mut input = "# comment\0remaining";
        super::comment::<_, ContextError, String>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "\0remaining");

        let mut input = "# before\n\0remaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            " before"
        );
        assert_eq!(input, "\n\0remaining");

        let mut input = "# before\0\nremaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            " before"
        );
        assert_eq!(input, "\0\nremaining");

        let mut input = "# comment  \r\nremaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            " comment  \r"
        );
        assert_eq!(input, "\nremaining");

        let mut input = "#\nremaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            ""
        );
        assert_eq!(input, "\nremaining");

        let mut input = "#\0remaining";
        assert_eq!(
            super::comment::<_, ContextError, String>
                .parse_next(&mut input)
                .map_err(anyhow::Error::msg)?,
            ""
        );
        assert_eq!(input, "\0remaining");

        Ok(())
    }

    #[test]
    fn comment_requires_marker() {
        assert!(super::comment::<_, ContextError, String>
            .parse("not a comment")
            .is_err());
    }
}
