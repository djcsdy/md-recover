use winnow::error::ParserError;
use winnow::stream::{Accumulate, AsChar, Compare, Stream, StreamIsPartial};
use winnow::Parser;

mod bare;

pub fn identifier<Input, Error, Output>(input: &mut Input) -> Result<Output, Error>
where
    Input: StreamIsPartial + Stream + Compare<char>,
    <Input as Stream>::Token: AsChar + Clone,
    Output: Accumulate<char>,
    Error: ParserError<Input>,
{
    bare::bare_identifier.parse_next(input)
}

#[cfg(test)]
mod test {
    use winnow::error::ContextError;
    use winnow::Parser;

    #[test]
    fn identifier() -> anyhow::Result<()> {
        assert_eq!(
            super::identifier::<_, ContextError, String>
                .parse("vg_name ")
                .map_err(anyhow::Error::msg)?,
            "vg_name"
        );

        Ok(())
    }
}
