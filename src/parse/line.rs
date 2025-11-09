use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Line {
    Comment(String),
    Rule(Rule)
}

#[derive(Debug, Error)]
pub enum ParseLineError {
    #[error(transparent)]
    ParseRuleError(#[from] ParseRuleError)
}

impl FromStr for Line {
    type Err = ParseLineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(if s.starts_with('!') {
            Self::Comment(s.into())
        } else {
            Self::Rule(s.parse()?)
        })
    }
}
