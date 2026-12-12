use std::collections::BTreeMap;

use icu_locale_core::LanguageIdentifier;

use crate::lexicon::read::unpack;
use crate::message::{ids, Message};
use crate::text::{self, CaseTransform};

pub const RESULTS: usize = 64;
pub const RECENTS: usize = 32;

const COMPONENT_GROUP: &str = "Component";
const VARIATION_SELECTOR: char = '\u{FE0F}';

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emoji {
    pub text: String,
    pub name: String,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub emojis: Vec<Emoji>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Names {
    name: String,
    keywords: Vec<String>,
}

#[derive(Debug, Default)]
pub struct EmojiData {
    groups: Vec<Group>,
    names: BTreeMap<String, BTreeMap<String, Names>>,
}

impl EmojiData {
    pub fn add_list(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        let source = unpack(bytes)?;
        let mut groups: Vec<Group> = Vec::new();
        for (i, line) in source.lines().enumerate() {
            if let Some(name) = line.strip_prefix("# group:") {
                groups.push(Group {
                    name: name.trim().to_string(),
                    emojis: Vec::new(),
                });
                continue;
            }
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let Some(entry) = parse_entry(line) else {
                return Err(vec![Message::new(ids::EMOJI_DATA_SYNTAX).arg("line", i + 1)]);
            };
            let Some((text, name)) = entry else {
                continue;
            };
            let Some(group) = groups.last_mut() else {
                return Err(vec![Message::new(ids::EMOJI_DATA_SYNTAX).arg("line", i + 1)]);
            };
            let base = name.split_once(": ").map(|(b, _)| b);
            match (base, group.emojis.last_mut()) {
                (Some(base), Some(last)) if last.name == base => last.variants.push(text),
                _ => group.emojis.push(Emoji {
                    text,
                    name,
                    variants: Vec::new(),
                }),
            }
        }
        groups.retain(|g| g.name != COMPONENT_GROUP && !g.emojis.is_empty());
        self.groups = groups;
        Ok(())
    }

    pub fn add_names(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        if locale.parse::<LanguageIdentifier>().is_err() {
            return Err(vec![
                Message::new(ids::I18N_INVALID_LOCALE).arg("locale", locale)
            ]);
        }
        let source = unpack(bytes)?;
        let mut found = BTreeMap::new();
        for (i, line) in source.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let mut fields = line.split('\t');
            let (Some(emoji), Some(name)) = (fields.next(), fields.next()) else {
                let m = Message::new(ids::EMOJI_NAMES_SYNTAX)
                    .arg("locale", locale)
                    .arg("line", i + 1);
                return Err(vec![m]);
            };
            let keywords = fields
                .next()
                .unwrap_or("")
                .split('|')
                .map(lower)
                .filter(|k| !k.is_empty())
                .collect();
            let names = Names {
                name: text::nfc(name.trim()),
                keywords,
            };
            found.insert(key(emoji), names);
        }
        self.names
            .entry(locale.to_string())
            .or_default()
            .extend(found);
        Ok(())
    }

    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    pub fn name(&self, chain: &[String], emoji: &str) -> Option<&str> {
        self.names_of(chain, emoji).map(|n| n.name.as_str())
    }

    pub fn search(&self, chain: &[String], query: &str, limit: usize) -> Vec<&Emoji> {
        let query = lower(query);
        if query.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(u8, usize, &Emoji)> = Vec::new();
        let all = self.groups.iter().flat_map(|g| g.emojis.iter());
        for (order, emoji) in all.enumerate() {
            let own = lower(&emoji.name);
            let names = self.names_of(chain, &emoji.text);
            let name = names.map_or(own.clone(), |n| lower(&n.name));
            let keywords = names.map(|n| n.keywords.as_slice()).unwrap_or_default();
            let score = if name.starts_with(&query) || own.starts_with(&query) {
                0
            } else if keywords.iter().any(|k| k.starts_with(&query)) {
                1
            } else if name.contains(&query) || own.contains(&query) {
                2
            } else {
                continue;
            };
            scored.push((score, order, emoji));
        }
        scored.sort_by_key(|(score, order, _)| (*score, *order));
        scored.into_iter().take(limit).map(|(_, _, e)| e).collect()
    }

    fn names_of(&self, chain: &[String], emoji: &str) -> Option<&Names> {
        let wanted = key(emoji);
        chain
            .iter()
            .find_map(|locale| self.names.get(locale).and_then(|m| m.get(&wanted)))
    }
}

fn parse_entry(line: &str) -> Option<Option<(String, String)>> {
    let (codes, rest) = line.split_once(';')?;
    let (status, comment) = rest.split_once('#')?;
    if status.trim() != "fully-qualified" {
        return Some(None);
    }
    let mut text = String::new();
    for code in codes.split_whitespace() {
        text.push(char::from_u32(u32::from_str_radix(code, 16).ok()?)?);
    }
    let mut words = comment.split_whitespace();
    words.next()?;
    words.next()?;
    let name = words.collect::<Vec<_>>().join(" ");
    if text.is_empty() || name.is_empty() {
        return None;
    }
    Some(Some((text, name)))
}

fn key(emoji: &str) -> String {
    emoji.chars().filter(|c| *c != VARIATION_SELECTOR).collect()
}

fn lower(text: &str) -> String {
    text::case_transform(text.trim(), CaseTransform::Lowercase)
}
