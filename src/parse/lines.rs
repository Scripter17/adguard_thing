use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lines(pub Vec<Line>);

#[derive(Debug, Error)]
pub enum ParseLinesError {
    #[error(transparent)]
    ParseLineError(#[from] ParseLineError)
}

impl FromStr for Lines {
    type Err = ParseLinesError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.lines().map(str::parse).collect::<Result<Vec<_>, _>>()?))
    }
}
