pub mod chakra;
mod physical;
mod touch;

use std::collections::BTreeMap;

use crate::i18n::Translations;
use crate::layout::{Key, Layout, Screen};
use crate::limits::BEFORE_CURSOR_MAX_CHARS;
use crate::message::Message;
use crate::settings::{BackspaceMode, LayoutSettings, Settings};
use crate::state::{OpenChakra, State};
use crate::text;

use chakra::ChakraTouch;

pub const MAIN_SCREEN: &str = "main";
pub const BACKSPACE_REPEAT_DELAY_MS: u64 = 400;
pub const BACKSPACE_REPEAT_INTERVAL_MS: u64 = 50;
pub const ESCALATION_THRESHOLD: u32 = 10;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyRef {
    pub row: usize,
    pub column: usize,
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
        keys: Vec<(KeyRef, RectPx)>,
        chakra_radius_px: f32,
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
    },
    PickSuggestion {
        index: u8,
        t: u64,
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
}

#[derive(Debug, Clone, PartialEq)]
struct Geometry {
    keyboard_rect: RectPx,
    optical_center: PointPx,
    keys: Vec<(KeyRef, RectPx)>,
    chakra_radius_px: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Touch {
    key: Option<KeyRef>,
    chakra: Option<ChakraTouch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TouchHold {
    id: u32,
    repeats: u32,
    next_at: u64,
}

pub struct Engine {
    layout: Layout,
    settings: Settings,
    warnings: Vec<Message>,
    translations: Translations,
    screen: String,
    previous: Option<String>,
    one_shot: bool,
    geometry: BTreeMap<String, Geometry>,
    touches: BTreeMap<u32, Touch>,
    pressed: Option<KeyRef>,
    before_cursor: String,
    last_input: Option<String>,
    touch_hold: Option<TouchHold>,
    physical_repeats: u32,
}

impl Engine {
    pub fn new(layout_bytes: &[u8], settings_bytes: &[u8]) -> Result<Self, Vec<Message>> {
        let layout = crate::layout::parse_layout(layout_bytes)?;
        let settings = crate::settings::parse_settings(settings_bytes)?;
        let mut warnings = layout.warnings;
        warnings.extend(settings.warnings);
        let mut translations = Translations::new();
        translations.set_ui_locales(&settings.value.global.ui_locales);
        Ok(Self {
            layout: layout.value,
            settings: settings.value,
            warnings,
            translations,
            screen: MAIN_SCREEN.to_string(),
            previous: None,
            one_shot: false,
            geometry: BTreeMap::new(),
            touches: BTreeMap::new(),
            pressed: None,
            before_cursor: String::new(),
            last_input: None,
            touch_hold: None,
            physical_repeats: 0,
        })
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn warnings(&self) -> &[Message] {
        &self.warnings
    }

    pub fn state(&self) -> State {
        State {
            screen: self.screen.clone(),
            pressed: self.pressed,
            chakra: self.open_chakra_state(),
            suggestions: Vec::new(),
        }
    }

    pub fn load_translations(&mut self, locale: &str, bytes: &[u8]) -> Result<(), Vec<Message>> {
        self.translations.load_translations(locale, bytes)
    }

    pub fn message(&self, id: &str, args: &[(&str, String)]) -> String {
        self.translations.message(id, args)
    }

    pub fn handle_event(&mut self, event: Event) -> Vec<Action> {
        let actions = self.dispatch(event);
        self.mirror(&actions);
        actions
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
                self.geometry.insert(screen, geometry);
                Vec::new()
            }
            Event::TouchDown { id, x, y, t } => self.touch_down(id, x, y, t),
            Event::TouchMove { id, x, y, .. } => self.touch_move(id, x, y),
            Event::TouchUp { id, .. } => self.touch_up(id),
            Event::TouchCancel { id, .. } => self.touch_cancel(id),
            Event::KeyDown { key, repeat, .. } => self.key_down(&key, repeat),
            Event::KeyUp { key, .. } => self.key_up(&key),
            Event::Timer { t } => self.timer(t),
            Event::Context { before_cursor, .. } => {
                let previous = std::mem::take(&mut self.before_cursor);
                self.set_before_cursor(&before_cursor);
                if self.before_cursor != previous {
                    self.last_input = None;
                }
                Vec::new()
            }
            Event::PickSuggestion { .. } => Vec::new(),
        }
    }

    fn swipe_active(&self) -> bool {
        let swipe_on = self.layout_settings().is_some_and(|s| s.swipe);
        self.layout.swipe_allowed && swipe_on
    }

    fn screens(&self) -> &BTreeMap<String, Screen> {
        match &self.layout.swipe_screens {
            Some(screens) if self.swipe_active() => screens,
            _ => &self.layout.screens,
        }
    }

    fn open_chakra_state(&self) -> Option<OpenChakra> {
        let chakra = self.touches.values().find_map(|t| t.chakra)?;
        let ring = self.key(chakra.key)?.chakra.as_ref()?;
        Some(OpenChakra {
            key: chakra.key,
            center_px: chakra.center,
            placement: chakra.placement,
            highlighted: chakra.highlighted,
            slots: chakra::slot_ranges(ring),
        })
    }

    fn layout_settings(&self) -> Option<&LayoutSettings> {
        self.settings.layouts.get(&self.layout.id)
    }

    fn key(&self, key_ref: KeyRef) -> Option<&Key> {
        let screen = self.screens().get(&self.screen)?;
        screen.rows.get(key_ref.row)?.keys.get(key_ref.column)
    }

    fn backspace_mode(&self) -> BackspaceMode {
        let own = self.layout_settings().and_then(|s| s.backspace);
        own.unwrap_or(self.settings.global.backspace)
    }

    fn escalated(&self, repeats: u32) -> bool {
        self.settings.global.backspace_repeat_escalation && repeats > ESCALATION_THRESHOLD
    }

    fn delete(&self, escalated: bool) -> Vec<Action> {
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
                    self.before_cursor.push_str(text);
                    self.last_input = Some(text.clone());
                }
                Action::DeleteBefore(text) => {
                    if let Some(rest) = self.before_cursor.strip_suffix(text.as_str()) {
                        self.before_cursor = rest.to_string();
                    }
                    self.last_input = None;
                }
                _ => {}
            }
        }
        let text = std::mem::take(&mut self.before_cursor);
        self.set_before_cursor(&text);
    }

    fn set_before_cursor(&mut self, text: &str) {
        let count = text.chars().count();
        let skip = count.saturating_sub(BEFORE_CURSOR_MAX_CHARS);
        let first = text.char_indices().nth(skip);
        let start = first.map_or(text.len(), |(i, _)| i);
        self.before_cursor = text[start..].to_string();
    }
}
