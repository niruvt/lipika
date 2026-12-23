use swarachakra_core::engine::{
    Action, Compass, Dir4, Event, Feedback, FieldInfo, FieldPurpose, Mods, PhysKey, PointPx, RectPx,
};

pub const SC_EVENT_SET_GEOMETRY: u32 = 0;
pub const SC_EVENT_SET_WHEEL: u32 = 1;
pub const SC_EVENT_PICK_ELEMENT: u32 = 2;
pub const SC_EVENT_TOUCH_DOWN: u32 = 3;
pub const SC_EVENT_TOUCH_MOVE: u32 = 4;
pub const SC_EVENT_TOUCH_UP: u32 = 5;
pub const SC_EVENT_TOUCH_CANCEL: u32 = 6;
pub const SC_EVENT_KEY_DOWN: u32 = 7;
pub const SC_EVENT_KEY_UP: u32 = 8;
pub const SC_EVENT_TIMER: u32 = 9;
pub const SC_EVENT_CONTEXT: u32 = 10;
pub const SC_EVENT_PICK_SUGGESTION: u32 = 11;
pub const SC_EVENT_EMOJI_CATEGORY: u32 = 12;
pub const SC_EVENT_PICK_EMOJI: u32 = 13;
pub const SC_EVENT_EMOJI_SEARCH: u32 = 14;
pub const SC_EVENT_CLOSE_EMOJI: u32 = 15;
pub const SC_EVENT_SET_DAY: u32 = 16;
pub const SC_EVENT_DISMISS: u32 = 17;
pub const SC_EVENT_SELECT_LAYOUT: u32 = 18;
pub const SC_EVENT_CONVERSION_FOCUS: u32 = 19;
pub const SC_EVENT_CONVERSION_RESIZE: u32 = 20;

pub const SC_PHYS_CODE: u32 = 0;
pub const SC_PHYS_CHAR: u32 = 1;
pub const SC_PHYS_ARROW: u32 = 2;
pub const SC_PHYS_NUMPAD: u32 = 3;
pub const SC_PHYS_ENTER: u32 = 4;
pub const SC_PHYS_SPACE: u32 = 5;
pub const SC_PHYS_ESCAPE: u32 = 6;
pub const SC_PHYS_BACKSPACE: u32 = 7;
pub const SC_PHYS_OTHER: u32 = 8;

pub const SC_MOD_CTRL: u32 = 1;
pub const SC_MOD_ALT: u32 = 2;
pub const SC_MOD_SHIFT: u32 = 4;
pub const SC_MOD_META: u32 = 8;

pub const SC_ACTION_COMMIT: u32 = 0;
pub const SC_ACTION_SET_COMPOSING: u32 = 1;
pub const SC_ACTION_FINISH_COMPOSING: u32 = 2;
pub const SC_ACTION_DELETE_BEFORE: u32 = 3;
pub const SC_ACTION_PASS_THROUGH: u32 = 4;
pub const SC_ACTION_STATE_CHANGED: u32 = 5;
pub const SC_ACTION_REQUEST_TIMER: u32 = 6;
pub const SC_ACTION_FEEDBACK: u32 = 7;
pub const SC_ACTION_SAVE_USER_DATA: u32 = 8;
pub const SC_ACTION_NEXT_LAYOUT: u32 = 9;
pub const SC_ACTION_NEXT_INPUT_METHOD: u32 = 10;
pub const SC_ACTION_HIDE: u32 = 11;
pub const SC_ACTION_DELETE_SELECTION: u32 = 12;
pub const SC_ACTION_SHOW_LAYOUTS: u32 = 13;

pub const SC_COMPASS_NONE: i32 = -1;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScStr {
    pub ptr: *const u8,
    pub len: usize,
}

impl ScStr {
    pub fn empty() -> Self {
        Self {
            ptr: std::ptr::null(),
            len: 0,
        }
    }

    pub fn of(bytes: &[u8]) -> Self {
        Self {
            ptr: bytes.as_ptr(),
            len: bytes.len(),
        }
    }
}

#[repr(C)]
#[derive(Debug)]
pub struct ScBuffer {
    pub ptr: *mut u8,
    pub len: usize,
    pub cap: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScPoint {
    pub x: f32,
    pub y: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScKeyRect {
    pub key: ScStr,
    pub rect: ScRect,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScKeyAngle {
    pub key: ScStr,
    pub start_angle: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScKeyCompass {
    pub key: ScStr,
    pub north: i32,
    pub east: i32,
    pub south: i32,
    pub west: i32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScEvent {
    pub kind: u32,
    pub id: u32,
    pub t: u64,
    pub x: f32,
    pub y: f32,
    pub index: u32,
    pub phys: u32,
    pub value: u32,
    pub mods: u32,
    pub purpose: u32,
    pub repeat: u8,
    pub no_learning: u8,
    pub has_selection: u8,
    pub text: ScStr,
    pub keyboard_rect: ScRect,
    pub optical_center: ScPoint,
    pub chakra_radius_px: f32,
    pub start_angle: f32,
    pub keys: *const ScKeyRect,
    pub keys_len: usize,
    pub angles: *const ScKeyAngle,
    pub angles_len: usize,
    pub compass: *const ScKeyCompass,
    pub compass_len: usize,
    pub share_empty: *const ScStr,
    pub share_empty_len: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ScAction {
    pub kind: u32,
    pub feedback: u32,
    pub at: u64,
    pub text: ScStr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bad {
    Null(&'static str),
    Utf8(&'static str),
    Value(&'static str),
}

pub(crate) unsafe fn arg_bytes<'a>(s: ScStr, name: &'static str) -> Result<&'a [u8], Bad> {
    if s.len == 0 {
        return Ok(&[]);
    }
    if s.ptr.is_null() {
        return Err(Bad::Null(name));
    }
    Ok(unsafe { std::slice::from_raw_parts(s.ptr, s.len) })
}

pub(crate) unsafe fn arg_text<'a>(s: ScStr, name: &'static str) -> Result<&'a str, Bad> {
    let raw = unsafe { arg_bytes(s, name) }?;
    std::str::from_utf8(raw).map_err(|_| Bad::Utf8(name))
}

pub(crate) unsafe fn list<'a, T>(
    ptr: *const T,
    len: usize,
    name: &'static str,
) -> Result<&'a [T], Bad> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(Bad::Null(name));
    }
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

fn rect(r: ScRect) -> RectPx {
    RectPx {
        x: r.x,
        y: r.y,
        width: r.width,
        height: r.height,
    }
}

fn slot(n: i32) -> Result<Option<u8>, Bad> {
    if n == SC_COMPASS_NONE {
        return Ok(None);
    }
    u8::try_from(n).map(Some).map_err(|_| Bad::Value("compass"))
}

fn small(n: u32, name: &'static str) -> Result<u8, Bad> {
    u8::try_from(n).map_err(|_| Bad::Value(name))
}

pub(crate) unsafe fn event(e: &ScEvent) -> Result<Event, Bad> {
    let event = match e.kind {
        SC_EVENT_SET_GEOMETRY => {
            let mut keys = Vec::new();
            for k in unsafe { list(e.keys, e.keys_len, "keys") }? {
                keys.push((unsafe { arg_text(k.key, "key") }?.to_string(), rect(k.rect)));
            }
            Event::SetGeometry {
                screen: unsafe { arg_text(e.text, "screen") }?.to_string(),
                keyboard_rect: rect(e.keyboard_rect),
                optical_center: PointPx {
                    x: e.optical_center.x,
                    y: e.optical_center.y,
                },
                keys,
                chakra_radius_px: e.chakra_radius_px,
            }
        }
        SC_EVENT_SET_WHEEL => {
            let mut per_key = Vec::new();
            for a in unsafe { list(e.angles, e.angles_len, "angles") }? {
                per_key.push((
                    unsafe { arg_text(a.key, "key") }?.to_string(),
                    a.start_angle,
                ));
            }
            let mut compass = Vec::new();
            for c in unsafe { list(e.compass, e.compass_len, "compass") }? {
                let points = Compass {
                    north: slot(c.north)?,
                    east: slot(c.east)?,
                    south: slot(c.south)?,
                    west: slot(c.west)?,
                };
                compass.push((unsafe { arg_text(c.key, "key") }?.to_string(), points));
            }
            let mut share_empty = Vec::new();
            for k in unsafe { list(e.share_empty, e.share_empty_len, "share_empty") }? {
                share_empty.push(unsafe { arg_text(*k, "share_empty") }?.to_string());
            }
            Event::SetWheel {
                start_angle: e.start_angle,
                per_key,
                compass,
                share_empty,
            }
        }
        SC_EVENT_PICK_ELEMENT => Event::PickElement {
            key: unsafe { arg_text(e.text, "key") }?.to_string(),
            index: small(e.index, "index")?,
            t: e.t,
        },
        SC_EVENT_TOUCH_DOWN => Event::TouchDown {
            id: e.id,
            x: e.x,
            y: e.y,
            t: e.t,
        },
        SC_EVENT_TOUCH_MOVE => Event::TouchMove {
            id: e.id,
            x: e.x,
            y: e.y,
            t: e.t,
        },
        SC_EVENT_TOUCH_UP => Event::TouchUp {
            id: e.id,
            x: e.x,
            y: e.y,
            t: e.t,
        },
        SC_EVENT_TOUCH_CANCEL => Event::TouchCancel { id: e.id, t: e.t },
        SC_EVENT_KEY_DOWN => Event::KeyDown {
            key: unsafe { phys(e) }?,
            mods: mods(e.mods),
            repeat: e.repeat != 0,
            t: e.t,
        },
        SC_EVENT_KEY_UP => Event::KeyUp {
            key: unsafe { phys(e) }?,
            mods: mods(e.mods),
            t: e.t,
        },
        SC_EVENT_TIMER => Event::Timer { t: e.t },
        SC_EVENT_DISMISS => Event::Dismiss { t: e.t },
        SC_EVENT_SELECT_LAYOUT => Event::SelectLayout {
            id: unsafe { arg_text(e.text, "id") }?.to_string(),
        },
        SC_EVENT_CONVERSION_FOCUS => Event::ConversionFocus {
            forward: e.index != 0,
        },
        SC_EVENT_CONVERSION_RESIZE => Event::ConversionResize { grow: e.index != 0 },
        SC_EVENT_CONTEXT => Event::Context {
            field: FieldInfo {
                purpose: purpose(e.purpose)?,
                no_learning: e.no_learning != 0,
            },
            before_cursor: unsafe { arg_text(e.text, "before_cursor") }?.to_string(),
            has_selection: e.has_selection != 0,
        },
        SC_EVENT_PICK_SUGGESTION => Event::PickSuggestion {
            index: small(e.index, "index")?,
            t: e.t,
        },
        SC_EVENT_EMOJI_CATEGORY => Event::EmojiCategory {
            index: small(e.index, "index")?,
        },
        SC_EVENT_PICK_EMOJI => Event::PickEmoji {
            text: unsafe { arg_text(e.text, "emoji") }?.to_string(),
            t: e.t,
        },
        SC_EVENT_EMOJI_SEARCH => Event::EmojiSearch {
            active: e.index != 0,
        },
        SC_EVENT_CLOSE_EMOJI => Event::CloseEmoji,
        SC_EVENT_SET_DAY => Event::SetDay { day: e.value },
        _ => return Err(Bad::Value("kind")),
    };
    Ok(event)
}

unsafe fn phys(e: &ScEvent) -> Result<PhysKey, Bad> {
    let key = match e.phys {
        SC_PHYS_CODE => PhysKey::Code(unsafe { arg_text(e.text, "code") }?.to_string()),
        SC_PHYS_CHAR => PhysKey::Char(char::from_u32(e.value).ok_or(Bad::Value("char"))?),
        SC_PHYS_ARROW => PhysKey::Arrow(match e.value {
            0 => Dir4::Up,
            1 => Dir4::Down,
            2 => Dir4::Left,
            3 => Dir4::Right,
            _ => return Err(Bad::Value("arrow")),
        }),
        SC_PHYS_NUMPAD => match small(e.value, "numpad")? {
            n @ 1..=9 => PhysKey::Numpad(n),
            _ => return Err(Bad::Value("numpad")),
        },
        SC_PHYS_ENTER => PhysKey::Enter,
        SC_PHYS_SPACE => PhysKey::Space,
        SC_PHYS_ESCAPE => PhysKey::Escape,
        SC_PHYS_BACKSPACE => PhysKey::Backspace,
        SC_PHYS_OTHER => PhysKey::Other,
        _ => return Err(Bad::Value("phys")),
    };
    Ok(key)
}

fn mods(bits: u32) -> Mods {
    Mods {
        ctrl: bits & SC_MOD_CTRL != 0,
        alt: bits & SC_MOD_ALT != 0,
        shift: bits & SC_MOD_SHIFT != 0,
        meta: bits & SC_MOD_META != 0,
    }
}

fn purpose(n: u32) -> Result<FieldPurpose, Bad> {
    let purpose = match n {
        0 => FieldPurpose::Normal,
        1 => FieldPurpose::Password,
        2 => FieldPurpose::Number,
        3 => FieldPurpose::Phone,
        4 => FieldPurpose::Email,
        5 => FieldPurpose::Url,
        _ => return Err(Bad::Value("purpose")),
    };
    Ok(purpose)
}

pub(crate) fn action(a: &Action) -> ScAction {
    let mut out = ScAction {
        kind: 0,
        feedback: 0,
        at: 0,
        text: ScStr::empty(),
    };
    match a {
        Action::Commit(s) => (out.kind, out.text) = (SC_ACTION_COMMIT, ScStr::of(s.as_bytes())),
        Action::SetComposing(s) => {
            (out.kind, out.text) = (SC_ACTION_SET_COMPOSING, ScStr::of(s.as_bytes()));
        }
        Action::FinishComposing => out.kind = SC_ACTION_FINISH_COMPOSING,
        Action::DeleteBefore(s) => {
            (out.kind, out.text) = (SC_ACTION_DELETE_BEFORE, ScStr::of(s.as_bytes()));
        }
        Action::PassThrough => out.kind = SC_ACTION_PASS_THROUGH,
        Action::StateChanged => out.kind = SC_ACTION_STATE_CHANGED,
        Action::RequestTimer { at } => (out.kind, out.at) = (SC_ACTION_REQUEST_TIMER, *at),
        Action::Feedback(f) => {
            let code = match f {
                Feedback::KeyTap => 0,
                Feedback::ChakraSelect => 1,
                Feedback::SwipeFailed => 2,
                Feedback::Error => 3,
            };
            (out.kind, out.feedback) = (SC_ACTION_FEEDBACK, code);
        }
        Action::SaveUserData(b) => (out.kind, out.text) = (SC_ACTION_SAVE_USER_DATA, ScStr::of(b)),
        Action::NextLayout => out.kind = SC_ACTION_NEXT_LAYOUT,
        Action::NextInputMethod => out.kind = SC_ACTION_NEXT_INPUT_METHOD,
        Action::Hide => out.kind = SC_ACTION_HIDE,
        Action::DeleteSelection => out.kind = SC_ACTION_DELETE_SELECTION,
        Action::ShowLayouts => out.kind = SC_ACTION_SHOW_LAYOUTS,
    }
    out
}
