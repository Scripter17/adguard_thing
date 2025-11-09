use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rule {
    pub exception: bool,
    pub pattern: Pattern,
    pub modifiers: Modifiers
}

static RULE_PARSER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(?P<exception>@@)?(?P<pattern>[^^$]*)\^?(?:\$(?P<modifiers>.+))$"#).unwrap());

#[derive(Debug, Error)]
pub enum ParseRuleError {
    #[error("{0}")]
    NoMatch(String),
    #[error(transparent)]
    ParsePatternError(#[from] ParsePatternError),
    #[error(transparent)]
    ParseModifiersError(#[from] ParseModifiersError)
}

impl FromStr for Rule {
    type Err = ParseRuleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let x = RULE_PARSER.captures(s).ok_or(Self::Err::NoMatch(s.into()))?;
        Ok(Self {
            exception: x.name("exception").is_some(),
            pattern  : x.name("pattern"  ).expect("A pattern").as_str().parse()?,
            modifiers: x.name("modifiers").expect("Modifiers").as_str().parse()?
        })
    }
}
