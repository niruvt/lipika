use std::collections::BTreeMap;

use crate::layout::InflectionClass;
use crate::message::{ids, Message};
use crate::text;

pub(crate) const SUFFIX_CLASS: &str = "suffixes";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Condition {
    Any,
    EndsWith(Vec<String>),
    Pattern(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Tail {
    Ending(String),
    Starts(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rule {
    pub strip: String,
    pub add: String,
    pub condition: Condition,
    pub tail: Tail,
    pub frequency: u64,
    pub prefix: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Class {
    pub attached: bool,
    pub open: bool,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum FlagMode {
    #[default]
    Char,
    Long,
    Num,
}

impl Class {
    pub fn from_layout(spec: &InflectionClass) -> Self {
        let condition = if spec.condition.is_empty() {
            Condition::Any
        } else {
            Condition::EndsWith(spec.condition.clone())
        };
        let rule = |tail: Tail, frequency: u64| Rule {
            strip: spec.strip.clone(),
            add: spec.add.clone(),
            condition: condition.clone(),
            tail,
            frequency,
            prefix: false,
        };
        let rules = if spec.starts.is_empty() {
            let n = spec.endings.len() as u64;
            spec.endings
                .iter()
                .zip(0u64..)
                .map(|(e, rank)| rule(Tail::Ending(e.clone()), n - rank))
                .collect()
        } else {
            vec![rule(Tail::Starts(spec.starts.clone()), 1)]
        };
        Self {
            attached: spec.attached,
            open: spec.applies_to_all,
            rules,
        }
    }
}

impl Rule {
    pub fn ending(&self) -> Option<&str> {
        match &self.tail {
            Tail::Ending(e) if !self.prefix => Some(e),
            _ => None,
        }
    }

    pub fn fits(&self, stem: &str) -> bool {
        match &self.condition {
            Condition::Any => true,
            Condition::EndsWith(list) => list.iter().any(|c| stem.ends_with(c.as_str())),
            Condition::Pattern(p) => pattern_fits(p, stem, self.prefix),
        }
    }

    pub fn apply(&self, stem: &str) -> Option<String> {
        if !self.fits(stem) {
            return None;
        }
        if self.prefix {
            let base = stem.strip_prefix(self.strip.as_str())?;
            return Some(text::nfc(&format!("{}{base}", self.add)));
        }
        let base = stem.strip_suffix(self.strip.as_str())?;
        let Tail::Ending(ending) = &self.tail else {
            return None;
        };
        Some(text::nfc(&format!("{base}{}{ending}", self.add)))
    }

    pub fn stems(&self, word: &str) -> Vec<(String, String)> {
        let mut out = Vec::new();
        if self.prefix {
            if let Some(rest) = word.strip_prefix(self.add.as_str()) {
                out.push((format!("{}{rest}", self.strip), String::new()));
            }
        } else {
            match &self.tail {
                Tail::Ending(ending) => {
                    let joined = format!("{}{ending}", self.add);
                    if let Some(rest) = word.strip_suffix(joined.as_str()) {
                        out.push((format!("{rest}{}", self.strip), ending.clone()));
                    }
                }
                Tail::Starts(starts) => {
                    for (i, _) in word.char_indices().skip(1) {
                        let tail = &word[i..];
                        let Some(after) = tail.strip_prefix(self.add.as_str()) else {
                            continue;
                        };
                        if starts.iter().any(|s| after.starts_with(s.as_str())) {
                            out.push((format!("{}{}", &word[..i], self.strip), after.to_string()));
                        }
                    }
                }
            }
        }
        out.retain(|(stem, _)| !stem.is_empty() && stem != word && self.fits(stem));
        out
    }
}

fn pattern_fits(pattern: &str, stem: &str, prefix: bool) -> bool {
    let units = units(pattern);
    let chars: Vec<char> = stem.chars().collect();
    if units.iter().all(|u| matches!(u, Unit::Any)) && units.len() <= 1 {
        return true;
    }
    if units.len() > chars.len() {
        return false;
    }
    let window = if prefix {
        &chars[..units.len()]
    } else {
        &chars[chars.len() - units.len()..]
    };
    units.iter().zip(window).all(|(u, c)| u.fits(*c))
}

enum Unit {
    Any,
    One(char),
    Set(Vec<char>, bool),
}

impl Unit {
    fn fits(&self, c: char) -> bool {
        match self {
            Unit::Any => true,
            Unit::One(x) => *x == c,
            Unit::Set(set, negated) => set.contains(&c) != *negated,
        }
    }
}

fn units(pattern: &str) -> Vec<Unit> {
    let mut out = Vec::new();
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        match c {
            '.' => out.push(Unit::Any),
            '[' => {
                let mut set = Vec::new();
                let mut negated = false;
                let mut first = true;
                for inner in chars.by_ref() {
                    if inner == ']' {
                        break;
                    }
                    if first && inner == '^' {
                        negated = true;
                    } else {
                        set.push(inner);
                    }
                    first = false;
                }
                out.push(Unit::Set(set, negated));
            }
            other => out.push(Unit::One(other)),
        }
    }
    out
}

pub(crate) fn flags(raw: &str, mode: FlagMode) -> Vec<String> {
    match mode {
        FlagMode::Char => raw.chars().map(String::from).collect(),
        FlagMode::Long => {
            let chars: Vec<char> = raw.chars().collect();
            chars.chunks(2).map(|c| c.iter().collect()).collect()
        }
        FlagMode::Num => raw
            .split(',')
            .map(str::trim)
            .filter(|f| !f.is_empty())
            .map(str::to_string)
            .collect(),
    }
}

pub(crate) type Affixes = (FlagMode, BTreeMap<String, Class>);

pub(crate) fn read_affixes(source: &str) -> Result<Affixes, Vec<Message>> {
    let mut mode = FlagMode::Char;
    let mut classes: BTreeMap<String, Class> = BTreeMap::new();
    for (i, line) in source.lines().enumerate() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let Some(&directive) = tokens.first() else {
            continue;
        };
        match directive {
            "FLAG" => {
                mode = match tokens.get(1).copied() {
                    Some("long") => FlagMode::Long,
                    Some("num") => FlagMode::Num,
                    _ => FlagMode::Char,
                };
            }
            "SFX" | "PFX" => {
                let prefix = directive == "PFX";
                let header = tokens.len() == 4
                    && matches!(tokens[2], "Y" | "N")
                    && tokens[3].parse::<u32>().is_ok();
                if header {
                    classes.entry(tokens[1].to_string()).or_insert(Class {
                        attached: true,
                        open: false,
                        rules: Vec::new(),
                    });
                    continue;
                }
                if tokens.len() < 4 {
                    let m = Message::new(ids::AFFIX_SYNTAX).arg("line", i + 1);
                    return Err(vec![m]);
                }
                let zero = |s: &str| {
                    if s == "0" {
                        String::new()
                    } else {
                        text::nfc(s)
                    }
                };
                let strip = zero(tokens[2]);
                let affix = zero(tokens[3].split('/').next().unwrap_or(""));
                let condition = match tokens.get(4).copied() {
                    None | Some(".") => Condition::Any,
                    Some(p) => Condition::Pattern(text::nfc(p)),
                };
                let (add, tail) = if prefix {
                    (affix, Tail::Ending(String::new()))
                } else {
                    (String::new(), Tail::Ending(affix))
                };
                let class = classes.entry(tokens[1].to_string()).or_insert(Class {
                    attached: true,
                    open: false,
                    rules: Vec::new(),
                });
                class.rules.push(Rule {
                    strip,
                    add,
                    condition,
                    tail,
                    frequency: 1,
                    prefix,
                });
            }
            _ => {}
        }
    }
    Ok((mode, classes))
}
