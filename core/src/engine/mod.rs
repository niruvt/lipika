pub mod chakra;
mod choice;
mod convert;
mod physical;
mod suggest;
mod swipe;
mod touch;

use std::collections::BTreeMap;

use crate::conversion::{self, Converter};
use crate::emoji::{self, EmojiData};
use crate::i18n::Translations;
use crate::layout::{Key, Layout, LayoutInfo, Screen, WordFormat, WordRole};
use crate::learn::{self, Store};
use crate::lexicon::{self, Lexicon};
use crate::limits::BEFORE_CURSOR_MAX_CHARS;
use crate::message::{ids, Message};
use crate::settings::{BackspaceMode, LayoutSettings, Settings};
use crate::speech;
use crate::state::{
    ConversionSegment, ConversionState, EmojiItem, EmojiState, OpenArray, Preview, State,
    Suggestion, SuggestionKind,
};
use crate::text;

use chakra::ChakraTouch;

pub const MAIN_SCREEN: &str = "main";
pub const BACKSPACE_REPEAT_DELAY_MS: u64 = 400;
pub const BACKSPACE_REPEAT_INTERVAL_MS: u64 = 50;
pub const ESCALATION_THRESHOLD: u32 = 10;
pub const SAVE_EVERY: u32 = 20;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PointPx {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RectPx {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl RectPx {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.width && y < self.y + self.height
    }
}

pub type KeyId = String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct KeyRef {
    index: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Compass {
    pub north: Option<u8>,
    pub east: Option<u8>,
    pub south: Option<u8>,
    pub west: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Wheel {
    pub start_angle: f32,
    pub per_key: Vec<(KeyId, f32)>,
    pub compass: Vec<(KeyId, Compass)>,
    pub share_empty: Vec<KeyId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir4 {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhysKey {
    Code(String),
    Char(char),
    Arrow(Dir4),
    Numpad(u8),
    Enter,
    Space,
    Escape,
    Backspace,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldPurpose {
    #[default]
    Normal,
    Password,
    Number,
    Phone,
    Email,
    Url,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FieldInfo {
    pub purpose: FieldPurpose,
    pub no_learning: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    SetGeometry {
        screen: String,
        keyboard_rect: RectPx,
        optical_center: PointPx,
        keys: Vec<(KeyId, RectPx)>,
        chakra_radius_px: f32,
    },
    SetWheel {
        start_angle: f32,
        per_key: Vec<(KeyId, f32)>,
        compass: Vec<(KeyId, Compass)>,
        share_empty: Vec<KeyId>,
    },
    PickElement {
        key: KeyId,
        index: u8,
        t: u64,
    },
    TouchDown {
        id: u32,
        x: f32,
        y: f32,
        t: u64,
    },
    TouchMove {
        id: u32,
        x: f32,
        y: f32,
        t: u64,
    },
    TouchUp {
        id: u32,
        x: f32,
        y: f32,
        t: u64,
    },
    TouchCancel {
        id: u32,
        t: u64,
    },
    KeyDown {
        key: PhysKey,
        mods: Mods,
        repeat: bool,
        t: u64,
    },
    KeyUp {
        key: PhysKey,
        mods: Mods,
        t: u64,
    },
    Timer {
        t: u64,
    },
    Context {
        field: FieldInfo,
        before_cursor: String,
        has_selection: bool,
    },
    PickSuggestion {
        index: u8,
        t: u64,
    },
    EmojiCategory {
        index: u8,
    },
    PickEmoji {
        text: String,
        t: u64,
    },
    EmojiSearch {
        active: bool,
    },
    CloseEmoji,
    Dismiss {
        t: u64,
    },
    SelectLayout {
        id: String,
    },
    ConversionFocus {
        forward: bool,
    },
    ConversionResize {
        grow: bool,
    },
    SetDay {
        day: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feedback {
    KeyTap,
    ChakraSelect,
    SwipeFailed,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Commit(String),
    SetComposing(String),
    FinishComposing,
    DeleteBefore(String),
    PassThrough,
    StateChanged,
    RequestTimer { at: u64 },
    Feedback(Feedback),
    SaveUserData(Vec<u8>),
    NextLayout,
    NextInputMethod,
    Hide,
    DeleteSelection,
    ShowLayouts,
}

#[derive(Debug, Clone, PartialEq)]
struct Geometry {
    keyboard_rect: RectPx,
    optical_center: PointPx,
    keys: Vec<(KeyId, RectPx)>,
    chakra_radius_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Touch {
    key: Option<KeyRef>,
    chakra: Option<ChakraTouch>,
    down: PointPx,
    dead_radius: f32,
    long_press_at: Option<u64>,
    long_pressed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActivePreview {
    prefix: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TouchHold {
    id: u32,
    repeats: u32,
    next_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EmojiView {
    category: usize,
    query: Option<String>,
}

pub struct Engine {
    layouts: Vec<Layout>,
    order: Vec<usize>,
    active: usize,
    settings: Settings,
    warnings: Vec<Message>,
    translations: Translations,
    speech_sources: BTreeMap<String, BTreeMap<String, String>>,
    lexicons: BTreeMap<String, Lexicon>,
    converters: BTreeMap<String, Box<dyn Converter>>,
    reading: String,
    converting: Option<convert::Converting>,
    master_emoji: bool,
    emoji_data: EmojiData,
    emoji_view: Option<EmojiView>,
    store: Store,
    key: Option<learn::Key>,
    day: u32,
    unsaved: u32,
    save_pending: bool,
    swipes: BTreeMap<u32, swipe::Path>,
    has_selection: bool,
    swipe_result: Option<(String, Vec<String>)>,
    screen: String,
    previous: Option<String>,
    one_shot: bool,
    locked: bool,
    preview: Option<ActivePreview>,
    geometry: BTreeMap<(String, String), Geometry>,
    wheels: BTreeMap<String, Wheel>,
    touches: BTreeMap<u32, Touch>,
    pressed: Option<KeyRef>,
    before_cursor: String,
    field: FieldInfo,
    last_input: Option<String>,
    touch_hold: Option<TouchHold>,
    physical_repeats: u32,
    physical_held: bool,
    backspace_tapped: Option<u64>,
    deferred: Option<u64>,
    choice: Option<choice::Choice>,
    picked_choice: Option<String>,
    provisional: Option<(String, String)>,
    picking: bool,
}

impl Engine {
    pub fn new(
        master_bytes: &[u8],
        layout_bytes: &[&[u8]],
        settings_bytes: &[u8],
    ) -> Result<Self, Vec<Message>> {
        let master = crate::master::parse_master(master_bytes)?;
        let master_emoji = master.value.emoji;
        let named = &master.value.layouts;
        let mut warnings = master.warnings;
        let mut errors = Vec::new();
        let mut layouts: Vec<Layout> = Vec::new();
        for (i, bytes) in layout_bytes.iter().enumerate() {
            let file = format!("#{}", i + 1);
            match crate::layout::parse_layout(bytes) {
                Ok(parsed) => {
                    let id = parsed.value.id.clone();
                    if layouts.iter().any(|l| l.id == id) {
                        let m = Message::new(ids::MASTER_DUPLICATE_LAYOUT);
                        errors.push(m.arg("id", id).arg("file", &file));
                    }
                    warnings.extend(parsed.warnings.into_iter().map(|m| m.arg("file", &file)));
                    layouts.push(parsed.value);
                }
                Err(found) => errors.extend(found.into_iter().map(|m| m.arg("file", &file))),
            }
        }
        let rank = |id: &str| {
            named
                .iter()
                .position(|n| n == id || n.strip_suffix(".toml") == Some(id))
                .unwrap_or(usize::MAX)
        };
        layouts.sort_by(|a, b| rank(&a.id).cmp(&rank(&b.id)).then_with(|| a.id.cmp(&b.id)));
        if !errors.is_empty() {
            return Err(errors);
        }
        let settings = crate::settings::parse_settings(settings_bytes)?;
        warnings.extend(settings.warnings);
        let settings = settings.value;
        let order = layout_order(&layouts, &settings, &mut warnings, &mut errors);
        check_backspace(&layouts, &settings, &mut errors);
        if !errors.is_empty() {
            return Err(errors);
        }
        let mut translations = Translations::new();
        translations.set_ui_locales(&settings.global.ui_locales);
        let converters = layouts
            .iter()
            .filter_map(|l| {
                l.conversion
                    .as_ref()
                    .map(|c| (l.id.clone(), conversion::converter(c.engine, &l.inflection)))
            })
            .collect();
        let lexicons = layouts
            .iter()
            .filter(|l| !l.inflection.classes.is_empty())
            .map(|l| (l.id.clone(), Lexicon::for_layout(l)))
            .collect();
        Ok(Self {
            layouts,
            order,
            active: 0,
            settings,
            warnings,
            translations,
            speech_sources: BTreeMap::new(),
            lexicons,
            converters,
            reading: String::new(),
            converting: None,
            master_emoji,
            emoji_data: EmojiData::default(),
            emoji_view: None,
            store: Store::default(),
            key: None,
            day: 0,
            unsaved: 0,
            save_pending: false,
            swipes: BTreeMap::new(),
            has_selection: false,
            swipe_result: None,
            screen: MAIN_SCREEN.to_string(),
            previous: None,
            one_shot: false,
            locked: false,
            preview: None,
            geometry: BTreeMap::new(),
            wheels: BTreeMap::new(),
            touches: BTreeMap::new(),
            pressed: None,
            before_cursor: String::new(),
            field: FieldInfo::default(),
            last_input: None,
            touch_hold: None,
            physical_repeats: 0,
            physical_held: false,
            backspace_tapped: None,
            deferred: None,
            choice: None,
            picked_choice: None,
            provisional: None,
            picking: false,
        })
    }

    pub fn layout(&self) -> &Layout {
        &self.layouts[self.order[self.active]]
    }

    pub fn backspace_modes(&self, layout_id: &str) -> Vec<BackspaceMode> {
        let layout = self.layouts.iter().find(|l| l.id == layout_id);
        layout
            .map(|l| l.backspace_modes.clone())
            .unwrap_or_default()
    }

    pub fn warnings(&self) -> &[Message] {
        &self.warnings
    }

    pub fn state(&self) -> State {
        State {
            layout: self.layout().id.clone(),
            screen: self.screen.clone(),
            pressed: self.pressed.and_then(|k| self.key_id(k)),
            array: self.open_array_state(),
            preview: self.preview_state(),
            suggestions: self.suggestions(),
            emoji_enabled: self.emoji_enabled(),
            layout_count: self.order.len(),
            emoji: self.emoji_state(),
            conversion: self.conversion_state(),
        }
    }

    pub fn load_translations(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        self.translations.load_translations(locale, bytes)
    }

    pub fn add_speech_source(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        let names = speech::parse_speech_source(locale, bytes)?;
        self.speech_sources
            .entry(locale.to_string())
            .or_default()
            .extend(names);
        Ok(())
    }

    pub fn add_word_source(
        &mut self,
        layout_id: &str,
        format: WordFormat,
        role: WordRole,
        bytes: &[u8],
    ) -> Result<(), Vec<Message>> {
        let Some(layout) = self.layouts.iter().find(|l| l.id == layout_id) else {
            let m = Message::new(ids::WORD_SOURCE_UNKNOWN_LAYOUT).arg("layout", layout_id);
            return Err(vec![m]);
        };
        let lexicon = self
            .lexicons
            .entry(layout_id.to_string())
            .or_insert_with(|| Lexicon::for_layout(layout));
        lexicon.add(layout, format, role, bytes)
    }

    pub fn layout_info(&self) -> Vec<LayoutInfo> {
        self.layouts.iter().map(Layout::info).collect()
    }

    pub fn lexicon(&self, layout_id: &str) -> Option<&Lexicon> {
        self.lexicons.get(layout_id)
    }

    pub fn compile_lexicon(&self) -> Vec<u8> {
        lexicon::compile(&self.lexicons)
    }

    pub fn load_compiled_lexicon(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        let mut loaded = lexicon::load(bytes)?;
        loaded.retain(|id, _| self.layouts.iter().any(|l| &l.id == id));
        self.lexicons.extend(loaded);
        for layout in &self.layouts {
            if !layout.inflection.classes.is_empty() {
                self.lexicons
                    .entry(layout.id.clone())
                    .or_insert_with(|| Lexicon::for_layout(layout));
            }
        }
        Ok(())
    }

    pub fn load_user_data(
        &mut self,
        blob: &[u8],
        key: &[u8; learn::KEY_BYTES],
    ) -> Result<(), Vec<Message>> {
        let key = learn::Key::new(*key);
        self.store = learn::open(blob, &key)?;
        self.key = Some(key);
        self.unsaved = 0;
        self.save_pending = false;
        Ok(())
    }

    pub fn export_user_data(&self) -> String {
        self.store.export()
    }

    pub fn wipe_user_data(&mut self) {
        self.store = Store::default();
        self.unsaved = 0;
        self.save_pending = true;
    }

    fn learning_allowed(&self) -> bool {
        let on = self.layout_settings().is_some_and(|s| s.learning);
        on && !self.settings.global.incognito
            && !self.field.no_learning
            && self.field.purpose != FieldPurpose::Password
    }

    fn learn_from(&mut self, before: &str, committed: &str) {
        if !self.learning_allowed() || !self.reading.is_empty() {
            return;
        }
        let after = format!("{before}{committed}");
        if text::current_word(&after).is_some() {
            return;
        }
        let words = text::words(&after);
        let Some(last) = words.last() else {
            return;
        };
        let end = last.as_ptr() as usize - after.as_ptr() as usize + last.len();
        if end < before.len() {
            return;
        }
        let word = text::nfc(last);
        let day = self.day;
        self.store.learn_word(&word, day);
        self.unsaved += 1;
        if words.len() >= 2 {
            let first = text::nfc(words[words.len() - 2]);
            self.store.learn_bigram(&first, &word, day);
            self.unsaved += 1;
        }
        let empty = Lexicon::default();
        let lexicon = self.lexicons.get(&self.layout().id).unwrap_or(&empty);
        if let Some(found) = lexicon.analyse(&word).into_iter().next() {
            self.store.learn_suffix(&found.stem, &found.ending, day);
            self.store.learn_word(&found.stem, day);
            self.unsaved += 2;
        }
    }

    fn save_if_due(&mut self, actions: &mut Vec<Action>) {
        let leaving = actions
            .iter()
            .any(|a| matches!(a, Action::Hide | Action::NextInputMethod));
        let due = self.save_pending || self.unsaved >= SAVE_EVERY || (leaving && self.unsaved > 0);
        if !due {
            return;
        }
        let Some(key) = &self.key else {
            return;
        };
        if let Some(blob) = learn::seal(&self.store, key) {
            actions.push(Action::SaveUserData(blob));
            self.unsaved = 0;
            self.save_pending = false;
        }
    }

    pub fn spoken_name(&self, output: &str) -> String {
        let output = text::nfc(output);
        let chain = speech::locale_chain(&self.settings.global.ui_locales);
        let own = &self.layout().speech;
        if let Some(name) = chain.iter().find_map(|l| own.get(l)?.get(&output)) {
            return name.clone();
        }
        if !text::unpronounceable(&output) {
            return output;
        }
        if let Some(name) = self.fallback_name(&chain, &output) {
            return name;
        }
        let parts: Vec<String> = output
            .chars()
            .map(|c| {
                let single = c.to_string();
                self.fallback_name(&chain, &single).unwrap_or(single)
            })
            .collect();
        parts.join(" ")
    }

    pub fn spoken_key_name(&self, screen: &str, id: &str) -> Option<String> {
        let key = self.screens().get(screen)?.key(id)?;
        if let Some(action) = key.action {
            return Some(self.translations.message(action.label_id(), &[]));
        }
        let shown = key.label.as_deref().or_else(|| key.text())?;
        Some(self.spoken_name(shown))
    }

    fn fallback_name(&self, chain: &[String], output: &str) -> Option<String> {
        let mut locales = chain
            .iter()
            .map(String::as_str)
            .chain([speech::UNICODE_NAMES_LOCALE]);
        let found = locales.find_map(|l| self.speech_sources.get(l)?.get(output));
        found.cloned()
    }

    pub fn message(&self, id: &str, args: &[(&str, String)]) -> String {
        self.translations.message(id, args)
    }

    pub fn handle_event(&mut self, event: Event) -> Vec<Action> {
        let typed = !matches!(
            event,
            Event::Context { .. }
                | Event::PickSuggestion { .. }
                | Event::SetGeometry { .. }
                | Event::SetWheel { .. }
                | Event::EmojiCategory { .. }
                | Event::PickEmoji { .. }
                | Event::EmojiSearch { .. }
                | Event::CloseEmoji
                | Event::Dismiss { .. }
                | Event::SelectLayout { .. }
                | Event::ConversionFocus { .. }
                | Event::ConversionResize { .. }
        );
        let searching = typed && self.searching();
        let converting = !searching
            && self.converters.contains_key(&self.layout().id)
            && !matches!(
                event,
                Event::Context { .. }
                    | Event::PickSuggestion { .. }
                    | Event::SetGeometry { .. }
                    | Event::SetWheel { .. }
                    | Event::Dismiss { .. }
                    | Event::SelectLayout { .. }
                    | Event::ConversionFocus { .. }
                    | Event::ConversionResize { .. }
            );
        let picked = matches!(event, Event::PickSuggestion { .. });
        let mut actions = self.dispatch(event);
        if !picked && !searching && !converting && self.provisional_word().is_some() {
            if let Some(at) = actions.iter().position(|a| matches!(a, Action::Commit(_))) {
                if let Action::Commit(text) = &actions[at] {
                    if text::attaches_to_previous(text) {
                        actions.insert(at, Action::DeleteBefore(" ".to_string()));
                    }
                }
            }
        }
        if !picked && !searching && !converting {
            actions = self.compose_with_before(actions);
        }
        let actions = if searching {
            self.search_input(actions)
        } else if converting {
            self.convert(actions)
        } else {
            actions
        };
        let mut actions = actions;
        self.mirror(&actions);
        if std::mem::take(&mut self.picking) {
            let word = text::words(&self.before_cursor)
                .last()
                .map(|w| text::nfc(w));
            self.provisional = word.map(|w| (self.before_cursor.clone(), w));
        }
        self.save_if_due(&mut actions);
        actions
    }

    fn compose_with_before(&self, actions: Vec<Action>) -> Vec<Action> {
        let mut before = self.before_cursor.clone();
        let mut out = Vec::with_capacity(actions.len());
        for action in actions {
            match action {
                Action::Commit(text) if !text.is_empty() => {
                    let cluster = before[text::last_cluster(&before)..].to_string();
                    let joined = text::nfc(&format!("{cluster}{text}"));
                    let parts = cluster.chars().count() + text.chars().count();
                    if !cluster.is_empty() && joined.chars().count() < parts {
                        before.truncate(before.len() - cluster.len());
                        before.push_str(&joined);
                        out.push(Action::DeleteBefore(cluster));
                        out.push(Action::Commit(joined));
                    } else {
                        before.push_str(&text);
                        out.push(Action::Commit(text));
                    }
                }
                Action::DeleteBefore(text) => {
                    if let Some(rest) = before.strip_suffix(text.as_str()) {
                        before = rest.to_string();
                    }
                    out.push(Action::DeleteBefore(text));
                }
                other => out.push(other),
            }
        }
        out
    }

    fn provisional_word(&self) -> Option<&str> {
        self.provisional
            .as_ref()
            .filter(|(before, _)| *before == self.before_cursor)
            .map(|(_, word)| word.as_str())
    }

    pub fn add_conversion_source(
        &mut self,
        layout_id: &str,
        bytes: &[u8],
    ) -> Result<(), Vec<Message>> {
        if !self.layouts.iter().any(|l| l.id == layout_id) {
            let m = Message::new(ids::WORD_SOURCE_UNKNOWN_LAYOUT).arg("layout", layout_id);
            return Err(vec![m]);
        }
        match self.converters.get_mut(layout_id) {
            Some(converter) => converter.add_source(bytes),
            None => Err(vec![
                Message::new(ids::CONVERSION_NOT_DECLARED).arg("layout", layout_id)
            ]),
        }
    }

    fn convert(&mut self, actions: Vec<Action>) -> Vec<Action> {
        let before = self.composing();
        let segmented = self.segmented();
        let mut out = Vec::new();
        for action in actions {
            if self.converting.is_some() {
                out.extend(self.converting_input(action));
                continue;
            }
            match action {
                Action::Commit(t) if t == " " && !self.reading.is_empty() && segmented => {
                    out.extend(self.start_conversion());
                }
                Action::Commit(t) if t == " " && !self.reading.is_empty() => {
                    let first = self.conversion_candidates().into_iter().next();
                    let reading = std::mem::take(&mut self.reading);
                    out.push(Action::Commit(first.unwrap_or(reading)));
                }
                Action::Commit(t) if t == "\n" && !self.reading.is_empty() => {
                    out.push(Action::Commit(std::mem::take(&mut self.reading)));
                }
                Action::Commit(t) if t != " " && t != "\n" => {
                    self.reading = text::nfc(&format!("{}{t}", self.reading));
                    out.push(Action::SetComposing(self.reading.clone()));
                }
                Action::DeleteBefore(_) if !self.reading.is_empty() => {
                    let cut = text::delete_before(&self.reading, BackspaceMode::Grapheme).len();
                    self.reading.truncate(self.reading.len() - cut);
                    out.push(Action::SetComposing(self.reading.clone()));
                }
                other => out.push(other),
            }
        }
        if self.composing() != before && !out.contains(&Action::StateChanged) {
            out.push(Action::StateChanged);
        }
        out
    }

    pub fn add_emoji_list(&mut self, bytes: &[u8]) -> Result<(), Vec<Message>> {
        self.emoji_data.add_list(bytes)
    }

    pub fn add_emoji_names(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        self.emoji_data.add_names(locale, bytes)
    }

    fn emoji_enabled(&self) -> bool {
        self.settings.global.emoji.unwrap_or(self.master_emoji)
    }

    pub(crate) fn open_emoji(&mut self) -> Vec<Action> {
        if !self.emoji_enabled() {
            return Vec::new();
        }
        self.emoji_view = Some(EmojiView {
            category: 0,
            query: None,
        });
        vec![Action::StateChanged]
    }

    fn searching(&self) -> bool {
        self.emoji_view.as_ref().is_some_and(|v| v.query.is_some())
    }

    fn search_input(&mut self, actions: Vec<Action>) -> Vec<Action> {
        let mut out = Vec::new();
        let mut changed = false;
        for action in actions {
            let Some(query) = self.emoji_view.as_mut().and_then(|v| v.query.as_mut()) else {
                out.push(action);
                continue;
            };
            match action {
                Action::Commit(t) if t == "\n" => {
                    if let Some(view) = self.emoji_view.as_mut() {
                        view.query = None;
                    }
                    changed = true;
                }
                Action::Commit(t) => {
                    *query = text::nfc(&format!("{query}{t}"));
                    changed = true;
                }
                Action::DeleteBefore(_) => {
                    let cut = text::delete_before(query, BackspaceMode::Grapheme).len();
                    query.truncate(query.len() - cut);
                    changed = true;
                }
                Action::StateChanged => changed = true,
                other => out.push(other),
            }
        }
        if changed {
            out.push(Action::StateChanged);
        }
        out
    }

    fn pick_emoji(&mut self, text: String) -> Vec<Action> {
        if text.is_empty() {
            return Vec::new();
        }
        if self.learning_allowed() {
            self.store.use_recent(&text);
            self.unsaved += 1;
        }
        vec![Action::Commit(text), Action::StateChanged]
    }

    fn emoji_state(&self) -> Option<EmojiState> {
        let view = self.emoji_view.as_ref()?;
        let chain = speech::locale_chain(&self.settings.global.ui_locales);
        let mut chain = chain;
        chain.push("en".to_string());
        let item = |e: &emoji::Emoji| EmojiItem {
            text: e.text.clone(),
            name: self
                .emoji_data
                .name(&chain, &e.text)
                .unwrap_or(&e.name)
                .to_string(),
            variants: e.variants.clone(),
        };
        let groups = self.emoji_data.groups();
        let emojis = match &view.query {
            Some(q) => self
                .emoji_data
                .search(&chain, q, emoji::RESULTS)
                .into_iter()
                .map(item)
                .collect(),
            None => groups
                .get(view.category)
                .map(|g| g.emojis.iter().map(item).collect())
                .unwrap_or_default(),
        };
        Some(EmojiState {
            loaded: !groups.is_empty(),
            categories: groups.iter().map(|g| g.name.clone()).collect(),
            category: view.category,
            emojis,
            query: view.query.clone(),
            recents: self.store.recents().to_vec(),
        })
    }

    fn conversion_candidates(&self) -> Vec<String> {
        match self.converters.get(&self.layout().id) {
            Some(c) if !self.reading.is_empty() => {
                c.candidates(&self.reading, suggest::CONVERSIONS)
            }
            _ => Vec::new(),
        }
    }

    fn dispatch(&mut self, event: Event) -> Vec<Action> {
        match event {
            Event::SetGeometry {
                screen,
                keyboard_rect,
                optical_center,
                keys,
                chakra_radius_px,
            } => {
                let geometry = Geometry {
                    keyboard_rect,
                    optical_center,
                    keys,
                    chakra_radius_px,
                };
                let layout = self.layout().id.clone();
                self.geometry.insert((layout, screen), geometry);
                Vec::new()
            }
            Event::SetWheel {
                start_angle,
                per_key,
                compass,
                share_empty,
            } => {
                let wheel = Wheel {
                    start_angle,
                    per_key,
                    compass,
                    share_empty,
                };
                let layout = self.layout().id.clone();
                self.wheels.insert(layout, wheel);
                Vec::new()
            }
            Event::PickElement { key, index, .. } => self.pick_element(&key, index),
            Event::TouchDown { id, x, y, t } => self.touch_down(id, x, y, t),
            Event::TouchMove { id, x, y, .. } => self.touch_move(id, x, y),
            Event::TouchUp { id, .. } => self.touch_up(id),
            Event::TouchCancel { id, .. } => self.touch_cancel(id),
            Event::KeyDown { key, repeat, t, .. } => self.key_down(&key, repeat, t),
            Event::KeyUp { key, .. } => self.key_up(&key),
            Event::Timer { t } => self.timer(t),
            Event::Context {
                field,
                before_cursor,
                has_selection,
            } => {
                self.has_selection = has_selection;
                let shown = self.suggestions();
                let mut reported = before_cursor;
                let mut out = Vec::new();
                let composing = self.composing();
                if !composing.is_empty() {
                    match reported.strip_suffix(composing.as_str()) {
                        Some(rest) => reported = rest.to_string(),
                        None => {
                            self.reading.clear();
                            self.converting = None;
                            out.push(Action::FinishComposing);
                        }
                    }
                }
                let previous = std::mem::take(&mut self.before_cursor);
                self.field = field;
                self.set_before_cursor(&reported);
                if self.before_cursor != previous {
                    self.last_input = None;
                    self.preview = None;
                }
                if self.suggestions() != shown {
                    out.push(Action::StateChanged);
                }
                out
            }
            Event::PickSuggestion { index, .. } => self.pick_suggestion(index),
            Event::EmojiCategory { index } => {
                let count = self.emoji_data.groups().len();
                match self.emoji_view.as_mut() {
                    Some(view) if usize::from(index) < count => {
                        view.category = usize::from(index);
                        view.query = None;
                        vec![Action::StateChanged]
                    }
                    _ => Vec::new(),
                }
            }
            Event::PickEmoji { text, .. } => self.pick_emoji(text),
            Event::EmojiSearch { active } => match self.emoji_view.as_mut() {
                Some(view) => {
                    view.query = active.then(String::new);
                    vec![Action::StateChanged]
                }
                None => Vec::new(),
            },
            Event::SetDay { day } => {
                self.day = day;
                Vec::new()
            }
            Event::Dismiss { .. } => self.dismiss(),
            Event::SelectLayout { id } => self.select_layout(&id),
            Event::ConversionFocus { forward } => self.focus_segment(forward),
            Event::ConversionResize { grow } => self.resize_segment(grow),
            Event::CloseEmoji => {
                if self.emoji_view.take().is_some() {
                    vec![Action::StateChanged]
                } else {
                    Vec::new()
                }
            }
        }
    }

    fn candidates(&self) -> Vec<suggest::Candidate> {
        if let Some(list) = self.choice_candidates() {
            return list;
        }
        if let Some((committed, alternatives)) = &self.swipe_result {
            if self.before_cursor.ends_with(committed.as_str()) && !alternatives.is_empty() {
                return alternatives
                    .iter()
                    .map(|alternative| suggest::Candidate {
                        shown: alternative.clone(),
                        kind: SuggestionKind::Completion,
                        delete: committed.clone(),
                        commit: alternative.clone(),
                    })
                    .collect();
            }
        }
        if let Some(list) = self.conversion_candidates_now() {
            return list
                .into_iter()
                .map(suggest::Candidate::conversion)
                .collect();
        }
        if !self.reading.is_empty() {
            return self
                .conversion_candidates()
                .into_iter()
                .map(suggest::Candidate::conversion)
                .collect();
        }
        let on = self.layout_settings().is_some_and(|s| s.suggestions);
        if !on || self.field.purpose == FieldPurpose::Password {
            return Vec::new();
        }
        let empty = Lexicon::default();
        let lexicon = self.lexicons.get(&self.layout().id).unwrap_or(&empty);
        suggest::candidates(
            lexicon,
            &self.store,
            &self.before_cursor,
            self.provisional_word(),
        )
    }

    fn suggestions(&self) -> Vec<Suggestion> {
        self.candidates()
            .iter()
            .map(suggest::Candidate::suggestion)
            .collect()
    }

    fn pick_suggestion(&mut self, index: u8) -> Vec<Action> {
        let Some(chosen) = self.candidates().into_iter().nth(usize::from(index)) else {
            return Vec::new();
        };
        if chosen.kind == SuggestionKind::Conversion && self.converting.is_some() {
            return self.pick_conversion(usize::from(index));
        }
        if chosen.kind == SuggestionKind::Conversion {
            self.reading.clear();
            return vec![Action::Commit(chosen.commit), Action::StateChanged];
        }
        if chosen.kind == SuggestionKind::DeleteChoice {
            return self.pick_choice(chosen);
        }
        let mut actions = Vec::new();
        if !chosen.delete.is_empty() {
            actions.push(Action::DeleteBefore(chosen.delete));
        }
        let mut commit = chosen.commit;
        commit.push(' ');
        actions.push(Action::Commit(commit));
        self.picking = true;
        actions.push(Action::StateChanged);
        actions
    }

    fn swipe_board(&self) -> swipe::Board {
        let keys: Vec<(String, RectPx)> = self
            .geometry()
            .map(|g| {
                g.keys
                    .iter()
                    .filter_map(|(id, rect)| {
                        let key = self.key(self.key_ref(id)?)?;
                        let usable = key.swipeable && key.action.is_none() && key.opens.is_none();
                        usable.then(|| key.text().map(|t| (t.to_string(), *rect)))?
                    })
                    .collect()
            })
            .unwrap_or_default();
        swipe::Board::new(&keys)
    }

    pub(super) fn swipe_key(&self, x: f32, y: f32) -> Option<String> {
        let key_ref = self.hit(x, y)?;
        let key = self.key(key_ref)?;
        let usable = key.swipeable && key.action.is_none() && key.opens.is_none();
        usable.then(|| self.key_id(key_ref)).flatten()
    }

    pub(super) fn finish_swipe(&mut self, path: &swipe::Path) -> Vec<Action> {
        let board = self.swipe_board();
        let empty = Lexicon::default();
        let lexicon = self.lexicons.get(&self.layout().id).unwrap_or(&empty);
        let mut words = swipe::decode(&board, lexicon, path).into_iter();
        let Some(top) = words.next() else {
            return vec![
                Action::StateChanged,
                Action::Feedback(Feedback::SwipeFailed),
            ];
        };
        let committed = format!("{top} ");
        self.swipe_result = Some((committed.clone(), words.collect()));
        vec![Action::Commit(committed), Action::StateChanged]
    }

    fn swipe_active(&self) -> bool {
        let swipe_on = self.layout_settings().is_some_and(|s| s.swipe);
        self.layout().swipe_allowed && swipe_on
    }

    fn screens(&self) -> &BTreeMap<String, Screen> {
        let layout = self.layout();
        match &layout.swipe_screens {
            Some(screens) if self.swipe_active() => screens,
            _ => &layout.screens,
        }
    }

    fn open_array_state(&self) -> Option<OpenArray> {
        let chakra = self.touches.values().find_map(|t| t.chakra)?;
        let key = self.key(chakra.key)?;
        let array = key.array.as_ref()?;
        let mut elements = if chakra.shared {
            chakra::shared_ranges(array, chakra.start_angle)
        } else {
            chakra::element_ranges(array, chakra.start_angle)
        };
        for range in &mut elements {
            if range.first == range.last && !range.text.is_empty() {
                let output = chakra::element_output(key, range.first);
                range.spoken = output.map(|o| self.spoken_name(&o)).unwrap_or_default();
            }
        }
        Some(OpenArray {
            key: key.id.clone(),
            highlighted: chakra.highlighted,
            elements,
            center_px: chakra.center,
            placement: chakra.placement,
        })
    }

    fn key_id(&self, key_ref: KeyRef) -> Option<KeyId> {
        self.key(key_ref).map(|k| k.id.clone())
    }

    fn shares_empty(&self, id: &str) -> bool {
        self.wheels
            .get(&self.layout().id)
            .is_some_and(|w| w.share_empty.iter().any(|k| k == id))
    }

    fn start_angle(&self, id: &str) -> f32 {
        let Some(wheel) = self.wheels.get(&self.layout().id) else {
            return 0.0;
        };
        let own = wheel.per_key.iter().find(|(key, _)| key == id);
        own.map_or(wheel.start_angle, |(_, angle)| *angle)
    }

    fn layout_settings(&self) -> Option<&LayoutSettings> {
        self.settings.layouts.get(&self.layout().id)
    }

    fn key(&self, key_ref: KeyRef) -> Option<&Key> {
        let screen = self.screens().get(&self.screen)?;
        screen.keys.get(key_ref.index)
    }

    fn key_ref(&self, id: &str) -> Option<KeyRef> {
        let screen = self.screens().get(&self.screen)?;
        let index = screen.keys.iter().position(|k| k.id == id)?;
        Some(KeyRef { index })
    }

    fn backspace_mode(&self) -> BackspaceMode {
        let own = self.layout_settings().and_then(|s| s.backspace);
        own.unwrap_or(self.layout().backspace)
    }

    fn escalated(&self, repeats: u32) -> bool {
        self.settings.global.backspace_repeat_escalation && repeats > ESCALATION_THRESHOLD
    }

    fn delete(&mut self, escalated: bool) -> Vec<Action> {
        if self.has_selection {
            self.has_selection = false;
            return vec![Action::DeleteSelection];
        }
        if !self.reading.is_empty() || self.searching() {
            return vec![Action::DeleteBefore(String::new())];
        }
        if self.provisional_word().is_some() {
            self.provisional = None;
            return vec![Action::DeleteBefore(" ".to_string())];
        }
        let mut mode = self.backspace_mode();
        if escalated {
            mode = BackspaceMode::Word;
        }
        let gone = match &self.last_input {
            Some(last)
                if mode == BackspaceMode::LastInput
                    && self.before_cursor.ends_with(last.as_str()) =>
            {
                last.as_str()
            }
            _ => text::delete_before(&self.before_cursor, mode),
        };
        if gone.is_empty() {
            return Vec::new();
        }
        vec![Action::DeleteBefore(gone.to_string())]
    }

    fn mirror(&mut self, actions: &[Action]) {
        for action in actions {
            match action {
                Action::Commit(text) => {
                    let before = self.before_cursor.clone();
                    self.learn_from(&before, text);
                    self.before_cursor.push_str(text);
                    self.last_input = Some(text.clone());
                    self.follow_preview(text);
                }
                Action::DeleteBefore(text) => {
                    if let Some(rest) = self.before_cursor.strip_suffix(text.as_str()) {
                        self.before_cursor = rest.to_string();
                    }
                    self.last_input = None;
                    self.preview = None;
                    if let Some(kept) = self.picked_choice.take() {
                        self.follow_preview(&kept);
                    }
                }
                Action::DeleteSelection => {
                    self.last_input = None;
                    self.preview = None;
                }
                Action::NextInputMethod | Action::Hide | Action::ShowLayouts => self.preview = None,
                _ => {}
            }
        }
        let text = std::mem::take(&mut self.before_cursor);
        self.set_before_cursor(&text);
    }

    fn follow_preview(&mut self, output: &str) {
        let triggered = self
            .layout()
            .preview
            .as_ref()
            .is_some_and(|p| p.starts_after.iter().any(|s| output.ends_with(s.as_str())));
        if !triggered {
            self.preview = None;
            return;
        }
        match &mut self.preview {
            Some(active) => active.prefix.push_str(output),
            None => {
                self.preview = Some(ActivePreview {
                    prefix: output.to_string(),
                })
            }
        }
    }

    fn preview_state(&self) -> Option<Preview> {
        let active = self.preview.as_ref()?;
        let preview = self.layout().preview.as_ref()?;
        Some(Preview {
            prefix: active.prefix.clone(),
            keys: preview.keys.clone(),
        })
    }

    fn geometry(&self) -> Option<&Geometry> {
        let key = (self.layout().id.clone(), self.screen.clone());
        self.geometry.get(&key)
    }

    fn select_layout(&mut self, id: &str) -> Vec<Action> {
        let Some(at) = self.order.iter().position(|&i| self.layouts[i].id == id) else {
            return Vec::new();
        };
        if at == self.active {
            return Vec::new();
        }
        self.active = at;
        self.reset_layout_state();
        vec![Action::StateChanged]
    }

    fn next_layout(&mut self) {
        self.active = (self.active + 1) % self.order.len();
        self.reset_layout_state();
    }

    fn previous_layout(&mut self) {
        self.active = (self.active + self.order.len() - 1) % self.order.len();
        self.reset_layout_state();
    }

    fn reset_layout_state(&mut self) {
        self.screen = MAIN_SCREEN.to_string();
        self.previous = None;
        self.one_shot = false;
        self.locked = false;
        self.preview = None;
        self.touches.clear();
        self.pressed = None;
        self.touch_hold = None;
        self.choice = None;
        self.deferred = None;
    }

    fn set_before_cursor(&mut self, text: &str) {
        let count = text.chars().count();
        let skip = count.saturating_sub(BEFORE_CURSOR_MAX_CHARS);
        let first = text.char_indices().nth(skip);
        let start = first.map_or(text.len(), |(i, _)| i);
        self.before_cursor = text[start..].to_string();
    }
}

fn layout_order(
    layouts: &[Layout],
    settings: &Settings,
    warnings: &mut Vec<Message>,
    errors: &mut Vec<Message>,
) -> Vec<usize> {
    let global = &settings.global;
    let known = |id: &String, path: &str, warnings: &mut Vec<Message>| {
        let found = layouts.iter().position(|l| &l.id == id);
        if found.is_none() {
            let m = Message::new(ids::SETTINGS_UNKNOWN_LAYOUT);
            warnings.push(m.arg("path", path).arg("id", id));
        }
        found
    };
    let mut order = Vec::new();
    for id in &global.layout_order {
        if let Some(i) = known(id, "global.layout_order", warnings) {
            if !order.contains(&i) {
                order.push(i);
            }
        }
    }
    for i in 0..layouts.len() {
        if !order.contains(&i) {
            order.push(i);
        }
    }
    if let Some(enabled) = &global.enabled {
        let mut allowed = Vec::new();
        for id in enabled {
            allowed.extend(known(id, "global.enabled", warnings));
        }
        order.retain(|i| allowed.contains(i));
    }
    if order.is_empty() {
        errors.push(Message::new(ids::SETTINGS_NO_LAYOUT_ENABLED));
    }
    order
}

fn check_backspace(layouts: &[Layout], settings: &Settings, errors: &mut Vec<Message>) {
    for layout in layouts {
        let Some(own) = settings.layouts.get(&layout.id) else {
            continue;
        };
        if let Some(mode) = own.backspace {
            if !layout.backspace_modes.contains(&mode) {
                let m = Message::new(ids::SETTINGS_BACKSPACE_UNAVAILABLE)
                    .arg("path", format!("layout.{}.backspace", layout.id))
                    .arg("mode", mode.name());
                errors.push(m);
            }
        }
    }
}
