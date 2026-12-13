use crate::lvm::metadata::parse::comment::comment;
use winnow::combinator::{alt, repeat};
use winnow::error::ParserError;
use winnow::stream::{AsChar, Compare, Stream, StreamIsPartial};
use winnow::Parser;

pub fn trivia<Input, Error>(input: &mut Input) -> Result<(), Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Error: ParserError<Input>,
{
    repeat(
        0..,
        alt((
            ' '.void(),
            '\x0C'.void(),
            '\n'.void(),
            '\r'.void(),
            '\t'.void(),
            comment.void(),
        )),
    )
    .parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn trivia() -> anyhow::Result<()> {
        super::trivia::<_, ContextError>
            .parse("   \t\n")
            .map_err(anyhow::Error::msg)?;

        super::trivia::<_, ContextError>
            .parse("# comment\n# another comment\n")
            .map_err(anyhow::Error::msg)?;

        super::trivia::<_, ContextError>
            .parse("  # comment\n   \t\n# another\n")
            .map_err(anyhow::Error::msg)?;

        let mut input = "text";
        super::trivia::<_, ContextError>
            .parse_next(&mut input)
            .map_err(anyhow::Error::msg)?;
        assert_eq!(input, "text");

        Ok(())
    }
}
