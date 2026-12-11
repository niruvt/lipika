use std::collections::BTreeMap;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::config::line_column;
use crate::limits::TRANSLATION_CATALOG_MAX_BYTES;
use crate::message::ids;

use crate::message::Message;

pub const SOURCE_LOCALE: &str = "en";

const ENGLISH: &str = include_str!("../../i18n/en/core.ftl");

pub struct Translations {
    bundles: BTreeMap<String, FluentBundle<FluentResource>>,
    ui_locales: Vec<String>,
}

impl Default for Translations {
    fn default() -> Self {
        Self::new()
    }
}

impl Translations {
    pub fn new() -> Self {
        let mut t = Self {
            bundles: BTreeMap::new(),
            ui_locales: Vec::new(),
        };
        let resource = match FluentResource::try_new(ENGLISH.to_string()) {
            Ok(resource) => resource,
            Err((resource, _)) => resource,
        };
        let english = SOURCE_LOCALE.parse::<LanguageIdentifier>();
        t.insert(english.unwrap_or_default(), resource);
        t
    }

    pub fn load_translations(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        if bytes.len() > TRANSLATION_CATALOG_MAX_BYTES {
            let m = Message::new(ids::FILE_TOO_LARGE)
                .arg("limit", TRANSLATION_CATALOG_MAX_BYTES)
                .arg("size", bytes.len());
            return Err(vec![m]);
        }
        let Ok(langid) = locale.parse::<LanguageIdentifier>() else {
            let m = Message::new(ids::I18N_INVALID_LOCALE);
            return Err(vec![m.arg("locale", locale)]);
        };
        let Ok(text) = std::str::from_utf8(bytes) else {
            return Err(vec![Message::new(ids::NOT_UTF8)]);
        };
        match FluentResource::try_new(text.to_string()) {
            Ok(resource) => {
                self.insert(langid, resource);
                Ok(())
            }
            Err((_, errors)) => {
                let mut messages = Vec::new();
                for e in &errors {
                    messages.push(syntax_error(locale, text, e.pos.start));
                }
                Err(messages)
            }
        }
    }

    pub fn set_ui_locales(&mut self, locales: &[String]) {
        self.ui_locales = locales.iter().map(String::as_str).map(normalize).collect();
    }

    pub fn has_message(&self, locale: &str, id: &str) -> bool {
        let bundle = self.bundles.get(&normalize(locale));
        bundle.is_some_and(|b| b.has_message(id))
    }

    pub fn message(&self, id: &str, args: &[(&str, String)]) -> String {
        let fluent_args = fluent_args(args);
        for locale in self.chain() {
            if let Some(text) = self.format(&locale, id, &fluent_args) {
                return text;
            }
        }
        id.to_string()
    }

    pub fn render(&self, message: &Message) -> String {
        self.message(message.id, &message.args)
    }

    fn insert(&mut self, locale: LanguageIdentifier, resource: FluentResource) {
        let key = locale.to_string();
        let mut bundle = FluentBundle::new(vec![locale]);
        bundle.add_resource_overriding(resource);
        self.bundles.insert(key, bundle);
    }

    fn chain(&self) -> Vec<String> {
        let mut chain = Vec::new();
        for locale in &self.ui_locales {
            chain.push(locale.clone());
            if let Some((language, _)) = locale.split_once('-') {
                chain.push(language.to_string());
            }
        }
        chain.push(SOURCE_LOCALE.to_string());
        chain
    }

    fn format(&self, locale: &str, id: &str, args: &FluentArgs) -> Option<String> {
        let bundle = self.bundles.get(locale)?;
        let pattern = bundle.get_message(id)?.value()?;
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(args), &mut errors);
        Some(text.into_owned())
    }
}

fn normalize(locale: &str) -> String {
    match locale.parse::<LanguageIdentifier>() {
        Ok(langid) => langid.to_string(),
        Err(_) => locale.to_string(),
    }
}

fn fluent_args<'a>(args: &'a [(&str, String)]) -> FluentArgs<'a> {
    let mut out = FluentArgs::new();
    for (name, value) in args {
        match value.parse::<i64>() {
            Ok(n) => out.set(*name, n),
            Err(_) => out.set(*name, value.as_str()),
        }
    }
    out
}

fn syntax_error(locale: &str, text: &str, offset: usize) -> Message {
    let (line, column) = line_column(text, offset);
    Message::new(ids::I18N_CATALOG_SYNTAX)
        .arg("locale", locale)
        .arg("line", line)
        .arg("column", column)
}
