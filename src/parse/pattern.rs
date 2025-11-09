use crate::prelude::*;

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Pattern {
    pub subdomains: bool,
    pub anchor_start: bool,
    pub anchor_end: bool,
    pub segments: Vec<Segment>
}

impl Pattern {
    pub fn to_regex(&self) -> String {
        let mut ret = String::new();
        if self.anchor_start {ret.push('^');} else {ret.push_str(".*");}
        if self.subdomains {ret.push_str(r"([^.]+\.)?");}
        for s in &self.segments {
            match s {
                Segment::Literal(x) => ret.push_str(&regex::escape(x)),
                Segment::Wildcard => ret.push_str(r".*")
            }
        }
        if self.anchor_end {ret.push('$');} else {ret.push_str(".*");}
        ret
    }
}

static A: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?P<wildcard>\*)|(?P<literal>[^*]+)"#).unwrap());

#[derive(Debug, Error)]
pub enum ParsePatternError {}

impl FromStr for Pattern {
    type Err = ParsePatternError;

    fn from_str(mut s: &str) -> Result<Self, Self::Err> {
        let mut ret = Self {
            subdomains: false,
            anchor_start: false,
            anchor_end: false,
            segments: Vec::new()
        };

        if let Some(x) = s.strip_prefix("||") {s = x; ret.subdomains = true;}
        if let Some(x) = s.strip_prefix("|" ) {s = x; ret.anchor_start = true;}
        if let Some(x) = s.strip_suffix("|" ) {s = x; ret.anchor_end = true;}
        
        for segment in A.captures_iter(s) {
            if let Some(literal) = segment.name("literal") {
                ret.segments.push(Segment::Literal(literal.as_str().into()))
            } else if segment.name("wildcard").is_some() {
                ret.segments.push(Segment::Wildcard)
            }
        }
        Ok(ret)
    }
}
