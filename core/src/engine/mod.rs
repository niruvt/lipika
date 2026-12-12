pub mod chakra;
mod physical;
mod touch;

use std::collections::BTreeMap;

use crate::i18n::Translations;
use crate::layout::{Key, Layout, PreviewMode, Screen};
use crate::limits::BEFORE_CURSOR_MAX_CHARS;
use crate::message::{ids, Message};
use crate::settings::{BackspaceMode, LayoutSettings, Settings};
use crate::state::{OpenChakra, Preview, State};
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
    down: PointPx,
    dead_radius: f32,
    long_press_at: Option<u64>,
    long_pressed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ActivePreview {
    mode: usize,
    prefix: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TouchHold {
    id: u32,
    repeats: u32,
    next_at: u64,
}

pub struct Engine {
    layouts: Vec<Layout>,
    order: Vec<usize>,
    active: usize,
    settings: Settings,
    warnings: Vec<Message>,
    translations: Translations,
    screen: String,
    previous: Option<String>,
    one_shot: bool,
    locked: bool,
    preview: Option<ActivePreview>,
    geometry: BTreeMap<(String, String), Geometry>,
    touches: BTreeMap<u32, Touch>,
    pressed: Option<KeyRef>,
    before_cursor: String,
    last_input: Option<String>,
    touch_hold: Option<TouchHold>,
    physical_repeats: u32,
}

impl Engine {
    pub fn new(
        master_bytes: &[u8],
        layout_bytes: &[&[u8]],
        settings_bytes: &[u8],
    ) -> Result<Self, Vec<Message>> {
        let master = crate::master::parse_master(master_bytes)?;
        let files = &master.value.layouts;
        if files.len() != layout_bytes.len() {
            let m = Message::new(ids::MASTER_LAYOUT_COUNT)
                .arg("expected", files.len())
                .arg("actual", layout_bytes.len());
            return Err(vec![m]);
        }
        let mut warnings = master.warnings;
        let mut errors = Vec::new();
        let mut layouts: Vec<Layout> = Vec::new();
        for (file, bytes) in files.iter().zip(layout_bytes) {
            match crate::layout::parse_layout(bytes) {
                Ok(parsed) => {
                    let id = parsed.value.id.clone();
                    if layouts.iter().any(|l| l.id == id) {
                        let m = Message::new(ids::MASTER_DUPLICATE_LAYOUT);
                        errors.push(m.arg("id", id).arg("file", file));
                    }
                    warnings.extend(parsed.warnings.into_iter().map(|m| m.arg("file", file)));
                    layouts.push(parsed.value);
                }
                Err(found) => errors.extend(found.into_iter().map(|m| m.arg("file", file))),
            }
        }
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
        Ok(Self {
            layouts,
            order,
            active: 0,
            settings,
            warnings,
            translations,
            screen: MAIN_SCREEN.to_string(),
            previous: None,
            one_shot: false,
            locked: false,
            preview: None,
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
            pressed: self.pressed,
            chakra: self.open_chakra_state(),
            preview: self.preview_state(),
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
                let layout = self.layout().id.clone();
                self.geometry.insert((layout, screen), geometry);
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
                    self.preview = None;
                }
                Vec::new()
            }
            Event::PickSuggestion { .. } => Vec::new(),
        }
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
        self.settings.layouts.get(&self.layout().id)
    }

    fn key(&self, key_ref: KeyRef) -> Option<&Key> {
        let screen = self.screens().get(&self.screen)?;
        screen.rows.get(key_ref.row)?.keys.get(key_ref.column)
    }

    fn backspace_mode(&self) -> BackspaceMode {
        let own = self.layout_settings().and_then(|s| s.backspace);
        own.unwrap_or(self.layout().backspace)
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
                    self.follow_preview(text);
                }
                Action::DeleteBefore(text) => {
                    if let Some(rest) = self.before_cursor.strip_suffix(text.as_str()) {
                        self.before_cursor = rest.to_string();
                    }
                    self.last_input = None;
                    self.preview = None;
                }
                Action::NextInputMethod | Action::Hide => self.preview = None,
                _ => {}
            }
        }
        let text = std::mem::take(&mut self.before_cursor);
        self.set_before_cursor(&text);
    }

    fn follow_preview(&mut self, output: &str) {
        let matches = |mode: &PreviewMode| mode.starts_after.iter().any(|s| output.ends_with(s));
        if let Some(active) = &mut self.preview {
            let layout = &self.layouts[self.order[self.active]];
            if layout.modes.get(active.mode).is_some_and(matches) {
                active.prefix.push_str(output);
                return;
            }
        }
        let mode = self.layout().modes.iter().position(matches);
        self.preview = mode.map(|mode| ActivePreview {
            mode,
            prefix: output.to_string(),
        });
    }

    fn preview_state(&self) -> Option<Preview> {
        let active = self.preview.as_ref()?;
        let mode = self.layout().modes.get(active.mode)?;
        Some(Preview {
            name: mode.name.clone(),
            prefix: active.prefix.clone(),
            keys: mode.keys.clone(),
        })
    }

    fn geometry(&self) -> Option<&Geometry> {
        let key = (self.layout().id.clone(), self.screen.clone());
        self.geometry.get(&key)
    }

    fn next_layout(&mut self) {
        self.active = (self.active + 1) % self.order.len();
        self.screen = MAIN_SCREEN.to_string();
        self.previous = None;
        self.one_shot = false;
        self.locked = false;
        self.preview = None;
        self.touches.clear();
        self.pressed = None;
        self.touch_hold = None;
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
