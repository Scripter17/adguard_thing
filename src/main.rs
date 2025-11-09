use regex_automata::{Regex, RegexBuilder};

pub mod parse;
pub mod intersect;

pub mod prelude {
    pub use std::str::FromStr;
    pub use std::sync::LazyLock;
    pub use std::collections::{BTreeMap, BTreeSet};
    pub use regex::Regex;
    pub use thiserror::Error;
    pub use serde::Serialize;

    pub use super::parse::prelude::*;
}
use prelude::*;

const LINES: &str = include_str!("../list.txt");

#[derive(Debug, Default)]
struct Output {
    modifiers: BTreeMap<Pattern, OutEntry>,
    exceptions: BTreeMap<Pattern, OutEntry>
}

#[derive(Debug)]
struct OutEntry {
    regex: Regex,
    all: bool,
    literals: BTreeSet<String>,
    regexes: Vec<RemoveParamModifierRegex>
}

fn main() {
    let mut ret = Output::default();

    let mut builder = RegexBuilder::new();
    builder.minimize(true);

    for line in LINES.lines() {
        if let Ok(Line::Rule(rule)) = Line::from_str(line) {
            let a = if rule.exception {
                &mut ret.exceptions
            } else {
                &mut ret.modifiers
            }.entry(rule.pattern).or_insert_with_key(|pattern| OutEntry {
                regex: builder.build(&pattern.to_regex()).unwrap(),
                all: false,
                literals: Default::default(),
                regexes: Default::default()
            });
            for b in rule.modifiers.0 {
                match b {
                    Modifier::RemoveParam(RemoveParamModifier::Literal(x)) => {a.literals.insert(x);},
                    Modifier::RemoveParam(RemoveParamModifier::Regex(x)) => a.regexes.push(x),
                    Modifier::RemoveParam(RemoveParamModifier::All) => a.all = true,
                    _ => {}
                }
            }
        }
    }

    for (xp, OutEntry {all: xall, regex: xr, literals: xpl, regexes: xpr}) in &ret.modifiers {
        println!("For {xp:?}");
        if *xall {println!("  All");}
        if !xpl.is_empty() {println!("  Lit: {xpl:?}");}
        if !xpr.is_empty() {println!("  Reg: {xpr:?}");}
        for (yp, OutEntry {all: yall, regex: yr, literals: ypl, regexes: ypr}) in &ret.exceptions {
            let a = *xall || ypl.iter().any(|a1| xpl.contains(a1));
            let b = !ypr.is_empty();
            if (a || b) && intersect::regex_overlap(xr, yr) {
                println!("    Unless: {yp:?}");
                if *yall {println!("      All");}
                if !ypl.is_empty() {println!("      Lit: {ypl:?}");}
                if !ypr.is_empty() {println!("      Reg: {ypr:?}");}
            }
        }
        println!();
    }
}
