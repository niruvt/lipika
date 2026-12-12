use std::collections::BTreeMap;

use icu_locale_core::LanguageIdentifier;

use crate::limits::SPEECH_SOURCE_MAX_BYTES;
use crate::message::{ids, Message};
use crate::text::nfc;

pub const UNICODE_NAMES_LOCALE: &str = "und";

pub fn parse_speech_source(
    locale: &str,
    bytes: &[u8],
) -> Result<BTreeMap<String, String>, Vec<Message>> {
    if locale.parse::<LanguageIdentifier>().is_err() {
        let m = Message::new(ids::I18N_INVALID_LOCALE).arg("locale", locale);
        return Err(vec![m]);
    }
    if bytes.len() > SPEECH_SOURCE_MAX_BYTES {
        let m = Message::new(ids::FILE_TOO_LARGE)
            .arg("limit", SPEECH_SOURCE_MAX_BYTES)
            .arg("size", bytes.len());
        return Err(vec![m]);
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return Err(vec![Message::new(ids::NOT_UTF8)]);
    };
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut names = BTreeMap::new();
    let mut errors = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('\t') {
            Some((output, name)) if !output.is_empty() && !name.trim().is_empty() => {
                names.insert(nfc(output), name.trim().to_string());
            }
            _ => {
                let m = Message::new(ids::SPEECH_SOURCE_SYNTAX)
                    .arg("locale", locale)
                    .arg("line", i + 1);
                errors.push(m);
            }
        }
    }
    if errors.is_empty() {
        Ok(names)
    } else {
        Err(errors)
    }
}

pub fn locale_chain(ui_locales: &[String]) -> Vec<String> {
    let mut chain: Vec<String> = Vec::new();
    for tag in ui_locales {
        let language = tag.split(['-', '_']).next().unwrap_or("");
        for candidate in [tag.as_str(), language] {
            if !candidate.is_empty() && !chain.iter().any(|c| c == candidate) {
                chain.push(candidate.to_string());
            }
        }
    }
    chain
}
