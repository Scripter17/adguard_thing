use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum RemoveParamModifier {
    All,
    Literal(String),
    Regex(RemoveParamModifierRegex)
}

static RPM_PARSER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^removeparam(?P<notall>=(?:(?P<regex>/.+)|(?P<literal>.+)))?$"#).unwrap());

#[derive(Debug, Error)]
pub enum ParseRemoveParamModifierError {
    #[error("{0}")]
    NoMatch(String),
    #[error(transparent)]
    ParseRemoveParamModifierRegexError(#[from] ParseRemoveParamModifierRegexError)
}

impl FromStr for RemoveParamModifier {
    type Err = ParseRemoveParamModifierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let x = RPM_PARSER.captures(s).ok_or(Self::Err::NoMatch(s.into()))?;
        Ok(if x.name("notall").is_none() {
            Self::All
        } else if let Some(literal) = x.name("literal") {
            Self::Literal(literal.as_str().into())
        } else {
            Self::Regex(x.name("regex").unwrap().as_str().parse()?)
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RemoveParamModifierRegex {
    pub pattern: String,
    pub options: String
}

#[derive(Debug, Error)]
pub enum ParseRemoveParamModifierRegexError {
    #[error("{0}")]
    NoMatch(String)
}

static RPMR_PARSER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^/(?P<pattern>(?:\\/|[^/])+)/(?P<options>\w*)$"#).unwrap());

impl FromStr for RemoveParamModifierRegex {
    type Err = ParseRemoveParamModifierRegexError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let x = RPMR_PARSER.captures(s).ok_or(Self::Err::NoMatch(s.into()))?;
        Ok(Self {
            pattern: x.name("pattern").unwrap().as_str().into(),
            options: x.name("options").unwrap().as_str().into()
        })
    }
}
