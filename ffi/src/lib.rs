#![allow(clippy::missing_safety_doc)]

mod json;
mod types;

use std::panic::{catch_unwind, AssertUnwindSafe};

use lipika_core::layout::{WordFormat, WordRole};
use lipika_core::message::ids;
use lipika_core::pack::{check_pack, PUBLIC_KEY_BYTES};
use lipika_core::shell::read_shell_config;
use lipika_core::{text, Action, Engine, Message};
use serde_json::Value;
use types::{arg_bytes, arg_text, list, Bad};

pub use types::*;

pub const LP_OK: i32 = 0;
pub const LP_ERROR: i32 = 1;
pub const LP_NULL_ARGUMENT: i32 = 2;
pub const LP_INVALID_ARGUMENT: i32 = 3;
pub const LP_NO_ENGINE: i32 = 4;
pub const LP_PANIC: i32 = 5;

pub const LP_USER_DATA_KEY_BYTES: usize = 32;

pub struct LpEngine {
    engine: Option<Engine>,
    errors: Vec<Message>,
    out: Vec<u8>,
    actions: Vec<Action>,
    c_actions: Vec<LpAction>,
}

enum Fail {
    Messages(Vec<Message>),
    Bad(Bad),
    NoEngine,
}

impl From<Bad> for Fail {
    fn from(bad: Bad) -> Self {
        Self::Bad(bad)
    }
}

impl From<Vec<Message>> for Fail {
    fn from(messages: Vec<Message>) -> Self {
        Self::Messages(messages)
    }
}

type Done = Result<(), Fail>;

impl LpEngine {
    fn new(engine: Option<Engine>, errors: Vec<Message>) -> Self {
        Self {
            engine,
            errors,
            out: Vec::new(),
            actions: Vec::new(),
            c_actions: Vec::new(),
        }
    }

    fn engine(&mut self) -> Result<&mut Engine, Fail> {
        self.engine.as_mut().ok_or(Fail::NoEngine)
    }

    fn reply(&mut self, bytes: Vec<u8>, out: *mut LpStr) -> Done {
        let out = unsafe { out.as_mut() }.ok_or(Bad::Null("out"))?;
        self.out = bytes;
        *out = LpStr::of(&self.out);
        Ok(())
    }

    fn reply_json(&mut self, value: &Value, out: *mut LpStr) -> Done {
        self.reply(value.to_string().into_bytes(), out)
    }
}

fn status(fail: Fail, errors: &mut Vec<Message>) -> i32 {
    match fail {
        Fail::Messages(list) => {
            *errors = list;
            LP_ERROR
        }
        Fail::Bad(Bad::Null(name)) => {
            *errors = vec![Message::new(ids::FFI_NULL_ARGUMENT).arg("name", name)];
            LP_NULL_ARGUMENT
        }
        Fail::Bad(Bad::Utf8(name) | Bad::Value(name)) => {
            *errors = vec![Message::new(ids::FFI_INVALID_ARGUMENT).arg("name", name)];
            LP_INVALID_ARGUMENT
        }
        Fail::NoEngine => {
            *errors = vec![Message::new(ids::FFI_NO_ENGINE)];
            LP_NO_ENGINE
        }
    }
}

fn guard(
    handle: *mut LpEngine,
    function: &'static str,
    f: impl FnOnce(&mut LpEngine) -> Done,
) -> i32 {
    let Some(h) = (unsafe { handle.as_mut() }) else {
        return LP_NULL_ARGUMENT;
    };
    h.errors.clear();
    match catch_unwind(AssertUnwindSafe(|| f(&mut *h))) {
        Ok(Ok(())) => LP_OK,
        Ok(Err(fail)) => status(fail, &mut h.errors),
        Err(_) => {
            h.engine = None;
            h.errors = vec![Message::new(ids::FFI_PANIC).arg("function", function)];
            LP_PANIC
        }
    }
}

fn buffer(bytes: Vec<u8>, out: *mut LpBuffer) -> Done {
    let out = unsafe { out.as_mut() }.ok_or(Bad::Null("out"))?;
    let mut bytes = std::mem::ManuallyDrop::new(bytes);
    *out = LpBuffer {
        ptr: bytes.as_mut_ptr(),
        len: bytes.len(),
        cap: bytes.capacity(),
    };
    Ok(())
}

unsafe fn build(
    master: LpStr,
    layouts: *const LpStr,
    layouts_len: usize,
    settings: LpStr,
) -> Result<Engine, Fail> {
    let master = unsafe { arg_bytes(master, "master") }?;
    let settings = unsafe { arg_bytes(settings, "settings") }?;
    if layouts_len > 0 && layouts.is_null() {
        return Err(Bad::Null("layouts").into());
    }
    let list: &[LpStr] = if layouts_len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(layouts, layouts_len) }
    };
    let mut files = Vec::with_capacity(list.len());
    for s in list {
        files.push(unsafe { arg_bytes(*s, "layout") }?);
    }
    Ok(Engine::new(master, &files, settings)?)
}

#[no_mangle]
pub unsafe extern "C" fn lp_engine_new(
    master: LpStr,
    layouts: *const LpStr,
    layouts_len: usize,
    settings: LpStr,
    out: *mut *mut LpEngine,
) -> i32 {
    let Some(out) = (unsafe { out.as_mut() }) else {
        return LP_NULL_ARGUMENT;
    };
    *out = std::ptr::null_mut();
    let built = catch_unwind(AssertUnwindSafe(|| {
        match unsafe { build(master, layouts, layouts_len, settings) } {
            Ok(engine) => (LP_OK, LpEngine::new(Some(engine), Vec::new())),
            Err(fail) => {
                let mut errors = Vec::new();
                let code = status(fail, &mut errors);
                (code, LpEngine::new(None, errors))
            }
        }
    }));
    match built {
        Ok((code, handle)) => {
            *out = Box::into_raw(Box::new(handle));
            code
        }
        Err(_) => {
            let errors = vec![Message::new(ids::FFI_PANIC).arg("function", "lp_engine_new")];
            *out = Box::into_raw(Box::new(LpEngine::new(None, errors)));
            LP_PANIC
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn lp_engine_free(engine: *mut LpEngine) {
    if engine.is_null() {
        return;
    }
    let handle = unsafe { Box::from_raw(engine) };
    let _ = catch_unwind(AssertUnwindSafe(move || drop(handle)));
}

#[no_mangle]
pub unsafe extern "C" fn lp_handle_event(
    engine: *mut LpEngine,
    event: *const LpEvent,
    actions: *mut *const LpAction,
    actions_len: *mut usize,
) -> i32 {
    guard(engine, "lp_handle_event", |h| {
        let event = unsafe { event.as_ref() }.ok_or(Bad::Null("event"))?;
        let actions = unsafe { actions.as_mut() }.ok_or(Bad::Null("actions"))?;
        let actions_len = unsafe { actions_len.as_mut() }.ok_or(Bad::Null("actions_len"))?;
        let event = unsafe { types::event(event) }?;
        let produced = h.engine()?.handle_event(event);
        h.actions = produced;
        h.c_actions = h.actions.iter().map(types::action).collect();
        *actions = h.c_actions.as_ptr();
        *actions_len = h.c_actions.len();
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_state(engine: *mut LpEngine, out: *mut LpStr) -> i32 {
    guard(engine, "lp_state", |h| {
        let value = json::state(&h.engine()?.state());
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_layout(engine: *mut LpEngine, out: *mut LpStr) -> i32 {
    guard(engine, "lp_layout", |h| {
        let value = json::layout(h.engine()?.layout());
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_layout_info(engine: *mut LpEngine, out: *mut LpStr) -> i32 {
    guard(engine, "lp_layout_info", |h| {
        let value = json::layout_info(&h.engine()?.layout_info());
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_warnings(engine: *mut LpEngine, out: *mut LpStr) -> i32 {
    guard(engine, "lp_warnings", |h| {
        let e: &Engine = h.engine()?;
        let value = json::messages(e.warnings(), Some(e));
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_backspace_modes(
    engine: *mut LpEngine,
    layout_id: LpStr,
    out: *mut LpStr,
) -> i32 {
    guard(engine, "lp_backspace_modes", |h| {
        let id = unsafe { arg_text(layout_id, "layout_id") }?;
        let value = json::modes(&h.engine()?.backspace_modes(id));
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_add_word_source(
    engine: *mut LpEngine,
    layout_id: LpStr,
    format: LpStr,
    role: LpStr,
    data: LpStr,
) -> i32 {
    guard(engine, "lp_add_word_source", |h| {
        let id = unsafe { arg_text(layout_id, "layout_id") }?;
        let format = unsafe { arg_text(format, "format") }?;
        let format = WordFormat::named(format).ok_or(Bad::Value("format"))?;
        let role = unsafe { arg_text(role, "role") }?;
        let role = WordRole::named(role).ok_or(Bad::Value("role"))?;
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.add_word_source(id, format, role, data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_add_conversion_source(
    engine: *mut LpEngine,
    layout_id: LpStr,
    data: LpStr,
) -> i32 {
    guard(engine, "lp_add_conversion_source", |h| {
        let id = unsafe { arg_text(layout_id, "layout_id") }?;
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.add_conversion_source(id, data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_add_emoji_list(engine: *mut LpEngine, data: LpStr) -> i32 {
    guard(engine, "lp_add_emoji_list", |h| {
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.add_emoji_list(data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_add_emoji_names(
    engine: *mut LpEngine,
    locale: LpStr,
    data: LpStr,
) -> i32 {
    guard(engine, "lp_add_emoji_names", |h| {
        let locale = unsafe { arg_text(locale, "locale") }?;
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.add_emoji_names(locale, data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_lexicon_complete(
    engine: *mut LpEngine,
    layout_id: LpStr,
    prefix: LpStr,
    limit: u32,
    out: *mut LpStr,
) -> i32 {
    guard(engine, "lp_lexicon_complete", |h| {
        let id = unsafe { arg_text(layout_id, "layout_id") }?;
        let prefix = unsafe { arg_text(prefix, "prefix") }?;
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let value = json::completions(h.engine()?.lexicon(id), prefix, limit);
        h.reply_json(&value, out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_add_speech_source(
    engine: *mut LpEngine,
    locale: LpStr,
    data: LpStr,
) -> i32 {
    guard(engine, "lp_add_speech_source", |h| {
        let locale = unsafe { arg_text(locale, "locale") }?;
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.add_speech_source(locale, data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_spoken_name(
    engine: *mut LpEngine,
    output: LpStr,
    out: *mut LpStr,
) -> i32 {
    guard(engine, "lp_spoken_name", |h| {
        let output = unsafe { arg_text(output, "output") }?;
        let name = h.engine()?.spoken_name(output);
        h.reply(name.into_bytes(), out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_spoken_key_name(
    engine: *mut LpEngine,
    screen: LpStr,
    key: LpStr,
    out: *mut LpStr,
) -> i32 {
    guard(engine, "lp_spoken_key_name", |h| {
        let screen = unsafe { arg_text(screen, "screen") }?;
        let key = unsafe { arg_text(key, "key") }?;
        let name = h.engine()?.spoken_key_name(screen, key).unwrap_or_default();
        h.reply(name.into_bytes(), out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_compile_lexicon(engine: *mut LpEngine, out: *mut LpBuffer) -> i32 {
    guard(engine, "lp_compile_lexicon", |h| {
        buffer(h.engine()?.compile_lexicon(), out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_load_compiled_lexicon(engine: *mut LpEngine, data: LpStr) -> i32 {
    guard(engine, "lp_load_compiled_lexicon", |h| {
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.load_compiled_lexicon(data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_load_user_data(
    engine: *mut LpEngine,
    blob: LpStr,
    key: *const u8,
) -> i32 {
    guard(engine, "lp_load_user_data", |h| {
        let blob = unsafe { arg_bytes(blob, "blob") }?;
        if key.is_null() {
            return Err(Bad::Null("key").into());
        }
        let key = unsafe { &*key.cast::<[u8; LP_USER_DATA_KEY_BYTES]>() };
        Ok(h.engine()?.load_user_data(blob, key)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_export_user_data(engine: *mut LpEngine, out: *mut LpBuffer) -> i32 {
    guard(engine, "lp_export_user_data", |h| {
        buffer(h.engine()?.export_user_data().into_bytes(), out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_wipe_user_data(engine: *mut LpEngine) -> i32 {
    guard(engine, "lp_wipe_user_data", |h| {
        h.engine()?.wipe_user_data();
        Ok(())
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_load_translations(
    engine: *mut LpEngine,
    locale: LpStr,
    data: LpStr,
) -> i32 {
    guard(engine, "lp_load_translations", |h| {
        let locale = unsafe { arg_text(locale, "locale") }?;
        let data = unsafe { arg_bytes(data, "data") }?;
        Ok(h.engine()?.load_translations(locale, data)?)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_message(
    engine: *mut LpEngine,
    id: LpStr,
    args_json: LpStr,
    out: *mut LpStr,
) -> i32 {
    guard(engine, "lp_message", |h| {
        let id = unsafe { arg_text(id, "id") }?;
        let raw = unsafe { arg_text(args_json, "args_json") }?;
        let args: Vec<(String, String)> = if raw.trim().is_empty() {
            Vec::new()
        } else {
            let Ok(Value::Object(map)) = serde_json::from_str::<Value>(raw) else {
                return Err(Bad::Value("args_json").into());
            };
            map.into_iter()
                .map(|(k, v)| match v {
                    Value::String(s) => (k, s),
                    other => (k, other.to_string()),
                })
                .collect()
        };
        let pairs: Vec<(&str, String)> =
            args.iter().map(|(k, v)| (k.as_str(), v.clone())).collect();
        let rendered = h.engine()?.message(id, &pairs);
        h.reply(rendered.into_bytes(), out)
    })
}

#[no_mangle]
pub unsafe extern "C" fn lp_unicode_version(
    major: *mut u32,
    minor: *mut u32,
    patch: *mut u32,
) -> i32 {
    let found = catch_unwind(text::unicode_version);
    let Ok((a, b, c)) = found else {
        return LP_PANIC;
    };
    let (Some(major), Some(minor), Some(patch)) = (
        unsafe { major.as_mut() },
        unsafe { minor.as_mut() },
        unsafe { patch.as_mut() },
    ) else {
        return LP_NULL_ARGUMENT;
    };
    (*major, *minor, *patch) = (u32::from(a), u32::from(b), u32::from(c));
    LP_OK
}

#[no_mangle]
pub unsafe extern "C" fn lp_toml_to_json(toml: LpStr, out: *mut LpBuffer) -> i32 {
    if out.is_null() {
        return LP_NULL_ARGUMENT;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let parsed = match unsafe { arg_bytes(toml, "toml") } {
            Ok(raw) => read_shell_config(raw),
            Err(bad) => {
                let mut errors = Vec::new();
                let code = status(Fail::Bad(bad), &mut errors);
                return (code, json::messages(&errors, None));
            }
        };
        match parsed {
            Ok(table) => (LP_OK, Value::from(serde_json::to_value(table).ok())),
            Err(errors) => (LP_ERROR, json::messages(&errors, None)),
        }
    }));
    let (code, value) = match result {
        Ok(pair) => pair,
        Err(_) => return LP_PANIC,
    };
    match buffer(value.to_string().into_bytes(), out) {
        Ok(()) => code,
        Err(_) => LP_NULL_ARGUMENT,
    }
}

#[no_mangle]
pub unsafe extern "C" fn lp_check_pack(
    manifest: LpStr,
    signature: LpStr,
    paths: *const LpStr,
    contents: *const LpStr,
    file_count: usize,
    keys: *const u8,
    key_count: usize,
    out: *mut LpBuffer,
) -> i32 {
    if out.is_null() {
        return LP_NULL_ARGUMENT;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let read = || -> Result<_, Bad> {
            let manifest = unsafe { arg_bytes(manifest, "manifest") }?;
            let signature = unsafe { arg_bytes(signature, "signature") }?;
            let paths = unsafe { list(paths, file_count, "paths") }?;
            let contents = unsafe { list(contents, file_count, "contents") }?;
            let mut files = Vec::with_capacity(file_count);
            for (path, bytes) in paths.iter().zip(contents) {
                files.push((unsafe { arg_text(*path, "paths") }?, unsafe {
                    arg_bytes(*bytes, "contents")
                }?));
            }
            let key_bytes = key_count
                .checked_mul(PUBLIC_KEY_BYTES)
                .ok_or(Bad::Value("keys"))?;
            let raw = unsafe { list(keys, key_bytes, "keys") }?;
            let trusted: Vec<[u8; PUBLIC_KEY_BYTES]> = (0..key_count)
                .map(|i| {
                    let mut key = [0u8; PUBLIC_KEY_BYTES];
                    key.copy_from_slice(&raw[i * PUBLIC_KEY_BYTES..(i + 1) * PUBLIC_KEY_BYTES]);
                    key
                })
                .collect();
            Ok((manifest, signature, files, trusted))
        };
        let (manifest, signature, files, trusted) = match read() {
            Ok(parts) => parts,
            Err(bad) => {
                let mut errors = Vec::new();
                let code = status(Fail::Bad(bad), &mut errors);
                return (code, json::messages(&errors, None));
            }
        };
        match check_pack(manifest, signature, &files, &trusted) {
            Ok(pack) => (LP_OK, json::pack(&pack)),
            Err(errors) => (LP_ERROR, json::messages(&errors, None)),
        }
    }));
    let (code, value) = match result {
        Ok(pair) => pair,
        Err(_) => return LP_PANIC,
    };
    match buffer(value.to_string().into_bytes(), out) {
        Ok(()) => code,
        Err(_) => LP_NULL_ARGUMENT,
    }
}

#[no_mangle]
pub unsafe extern "C" fn lp_free_buffer(buffer: LpBuffer) {
    if buffer.ptr.is_null() {
        return;
    }
    drop(unsafe { Vec::from_raw_parts(buffer.ptr, buffer.len, buffer.cap) });
}

#[no_mangle]
pub unsafe extern "C" fn lp_last_error(engine: *mut LpEngine, out: *mut LpStr) -> i32 {
    let Some(h) = (unsafe { engine.as_mut() }) else {
        return LP_NULL_ARGUMENT;
    };
    let result = catch_unwind(AssertUnwindSafe(|| {
        let value = json::messages(&h.errors, h.engine.as_ref());
        h.reply_json(&value, out)
    }));
    match result {
        Ok(Ok(())) => LP_OK,
        Ok(Err(_)) => LP_NULL_ARGUMENT,
        Err(_) => LP_PANIC,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panic_becomes_a_status() {
        let mut handle = LpEngine::new(None, Vec::new());
        let code = guard(&mut handle, "test", |_| panic!("boom"));
        assert_eq!(code, LP_PANIC);
        assert_eq!(handle.errors[0].id, ids::FFI_PANIC);
        assert!(handle.engine.is_none());
    }
}
