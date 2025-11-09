use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Modifiers(pub Vec<Modifier>);

#[derive(Debug, Error)]
pub enum ParseModifiersError {
    #[error(transparent)]
    ParseModifierError(#[from] ParseModifierError)
}

static B: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(\\,|[^,])+"#).unwrap());

impl FromStr for Modifiers {
    type Err = ParseModifiersError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(B.find_iter(s).map(|x| x.as_str().parse()).collect::<Result<Vec<_>, _>>()?))
    }
}
