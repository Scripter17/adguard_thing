use crate::prelude::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Modifier {
    RemoveParam(RemoveParamModifier),
    Other {
        name: String,
        value: Option<String>
    }
}

#[derive(Debug, Error)]
pub enum ParseModifierError {
    #[error(transparent)]
    ParseRemoveParamModifierError(#[from] ParseRemoveParamModifierError)
}

impl FromStr for Modifier {
    type Err = ParseModifierError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(if s.starts_with("removeparam") {
            Self::RemoveParam(s.parse()?)
        } else {
            let (name, value) = match s.split_once('=') {
                Some((name, value)) => (name.into(), Some(value.into())),
                None => (s.into(), None)
            };
            Self::Other {
                name,
                value
            }
        })
    }
}
