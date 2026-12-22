use std::ptr;

use serde_json::Value;
use swarachakra_core::limits::{
    LAYOUT_FILE_MAX_BYTES, MASTER_FILE_MAX_BYTES, SETTINGS_FILE_MAX_BYTES, SPEECH_SOURCE_MAX_BYTES,
    TRANSLATION_CATALOG_MAX_BYTES, WORD_SOURCE_MAX_BYTES,
};
use swarachakra_core::message::ids;
use swarachakra_ffi::*;

const MASTER: &str = "format_version = 1\nlayouts = [\"x.toml\"]\n";
const LAYOUT: &str = "format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\n\
                      script = \"Latn\"\n[key.bksp]\naction = \"backspace\"\n\
                      [screen.main]\nkeys = [\"a\", \"b\", \"@bksp\"]\n";
const SETTINGS: &str = "format_version = 1\n";
const HIVE: &[u8] = include_bytes!("../../android/app/src/main/assets/shell/hive.toml");
const LAYOUT_FILES: [(&str, &[u8]); 13] = [
    (
        "asomiya",
        include_bytes!("../../packs/asomiya/asomiya.toml"),
    ),
    ("bangla", include_bytes!("../../packs/bangla/bangla.toml")),
    (
        "gujarati",
        include_bytes!("../../packs/gujarati/gujarati.toml"),
    ),
    ("hindi", include_bytes!("../../packs/hindi/hindi.toml")),
    (
        "japanese",
        include_bytes!("../../packs/japanese/japanese.toml"),
    ),
    (
        "kannada",
        include_bytes!("../../packs/kannada/kannada.toml"),
    ),
    ("korean", include_bytes!("../../packs/korean/korean.toml")),
    ("latin", include_bytes!("../../layouts/latin.toml")),
    (
        "malayalam",
        include_bytes!("../../packs/malayalam/malayalam.toml"),
    ),
    (
        "marathi",
        include_bytes!("../../packs/marathi/marathi.toml"),
    ),
    ("odia", include_bytes!("../../packs/odia/odia.toml")),
    (
        "punjabi",
        include_bytes!("../../packs/punjabi/punjabi.toml"),
    ),
    ("telugu", include_bytes!("../../packs/telugu/telugu.toml")),
];

fn s(text: &[u8]) -> ScStr {
    ScStr {
        ptr: text.as_ptr(),
        len: text.len(),
    }
}

fn read(out: ScStr) -> String {
    if out.len == 0 {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(out.ptr, out.len) };
    String::from_utf8(bytes.to_vec()).expect("utf-8")
}

fn new_engine(master: &[u8], layout: &[u8], settings: &[u8]) -> (i32, *mut ScEngine) {
    let mut engine = ptr::null_mut();
    let layouts = [s(layout)];
    let code = unsafe { sc_engine_new(s(master), layouts.as_ptr(), 1, s(settings), &mut engine) };
    assert!(!engine.is_null());
    (code, engine)
}

fn good() -> *mut ScEngine {
    let (code, engine) = new_engine(MASTER.as_bytes(), LAYOUT.as_bytes(), SETTINGS.as_bytes());
    assert_eq!(code, SC_OK);
    engine
}

fn error_ids(engine: *mut ScEngine) -> Vec<String> {
    let mut out = ScStr {
        ptr: ptr::null(),
        len: 0,
    };
    assert_eq!(unsafe { sc_last_error(engine, &mut out) }, SC_OK);
    let value: Value = serde_json::from_str(&read(out)).expect("json");
    let list = value.as_array().expect("array");
    for m in list {
        assert!(m["text"].as_str().is_some_and(|t| !t.is_empty()), "{m}");
    }
    list.iter()
        .filter_map(|m| m["id"].as_str().map(str::to_string))
        .collect()
}

fn blank_event(kind: u32) -> ScEvent {
    ScEvent {
        kind,
        id: 1,
        t: 0,
        x: 0.0,
        y: 0.0,
        index: 0,
        phys: 0,
        value: 0,
        mods: 0,
        purpose: 0,
        repeat: 0,
        no_learning: 0,
        has_selection: 0,
        text: ScStr {
            ptr: ptr::null(),
            len: 0,
        },
        keyboard_rect: ScRect {
            x: 0.0,
            y: 0.0,
            width: 300.0,
            height: 100.0,
        },
        optical_center: ScPoint { x: 150.0, y: 50.0 },
        chakra_radius_px: 80.0,
        start_angle: 0.0,
        keys: ptr::null(),
        keys_len: 0,
        angles: ptr::null(),
        angles_len: 0,
        compass: ptr::null(),
        compass_len: 0,
        share_empty: ptr::null(),
        share_empty_len: 0,
    }
}

fn send(engine: *mut ScEngine, event: &ScEvent) -> (i32, Vec<(u32, String)>) {
    let mut actions: *const ScAction = ptr::null();
    let mut count = 0usize;
    let code = unsafe { sc_handle_event(engine, event, &mut actions, &mut count) };
    if code != SC_OK {
        return (code, Vec::new());
    }
    let list = unsafe { std::slice::from_raw_parts(actions, count) };
    let found = list.iter().map(|a| (a.kind, read(a.text))).collect();
    (code, found)
}

#[test]
fn inputs_over_every_limit_are_errors() {
    let big = |n: usize| vec![b'#'; n + 1];
    let cases = [
        (
            big(MASTER_FILE_MAX_BYTES),
            LAYOUT.as_bytes().to_vec(),
            SETTINGS.as_bytes().to_vec(),
        ),
        (
            MASTER.as_bytes().to_vec(),
            big(LAYOUT_FILE_MAX_BYTES),
            SETTINGS.as_bytes().to_vec(),
        ),
        (
            MASTER.as_bytes().to_vec(),
            LAYOUT.as_bytes().to_vec(),
            big(SETTINGS_FILE_MAX_BYTES),
        ),
    ];
    for (master, layout, settings) in cases {
        let (code, engine) = new_engine(&master, &layout, &settings);
        assert_eq!(code, SC_ERROR);
        assert!(error_ids(engine).contains(&ids::FILE_TOO_LARGE.to_string()));
        let mut out = ScStr {
            ptr: ptr::null(),
            len: 0,
        };
        assert_eq!(unsafe { sc_state(engine, &mut out) }, SC_NO_ENGINE);
        unsafe { sc_engine_free(engine) };
    }
    let engine = good();
    let x = s(b"x");
    let words = big(WORD_SOURCE_MAX_BYTES);
    let code = unsafe { sc_add_word_source(engine, x, s(b"plain"), s(b"words"), s(&words)) };
    assert_eq!(code, SC_ERROR);
    assert_eq!(error_ids(engine), [ids::FILE_TOO_LARGE]);
    let catalog = big(TRANSLATION_CATALOG_MAX_BYTES);
    assert_eq!(
        unsafe { sc_load_translations(engine, s(b"mr"), s(&catalog)) },
        SC_ERROR
    );
    assert_eq!(error_ids(engine), [ids::FILE_TOO_LARGE]);
    let names = big(SPEECH_SOURCE_MAX_BYTES);
    assert_eq!(
        unsafe { sc_add_speech_source(engine, s(b"und"), s(&names)) },
        SC_ERROR
    );
    assert_eq!(error_ids(engine), [ids::FILE_TOO_LARGE]);
    assert_eq!(
        unsafe { sc_load_compiled_lexicon(engine, s(&words)) },
        SC_ERROR
    );
    assert_eq!(error_ids(engine), [ids::LEXICON_CACHE_INVALID]);
    let mut context = blank_event(SC_EVENT_CONTEXT);
    let long = "क".repeat(10_000);
    context.text = s(long.as_bytes());
    assert_eq!(send(engine, &context).0, SC_OK);
    unsafe { sc_engine_free(engine) };
}

#[test]
fn bad_arguments_are_errors_not_crashes() {
    let engine = good();
    let mut out = ScStr {
        ptr: ptr::null(),
        len: 0,
    };
    assert_eq!(
        unsafe { sc_state(ptr::null_mut(), &mut out) },
        SC_NULL_ARGUMENT
    );
    assert_eq!(
        unsafe { sc_state(engine, ptr::null_mut()) },
        SC_NULL_ARGUMENT
    );
    assert_eq!(error_ids(engine), [ids::FFI_NULL_ARGUMENT]);
    let dangling = ScStr {
        ptr: ptr::null(),
        len: 4,
    };
    assert_eq!(
        unsafe { sc_spoken_name(engine, dangling, &mut out) },
        SC_NULL_ARGUMENT
    );
    let broken = [0xff, 0xfe];
    assert_eq!(
        unsafe { sc_spoken_name(engine, s(&broken), &mut out) },
        SC_INVALID_ARGUMENT
    );
    assert_eq!(error_ids(engine), [ids::FFI_INVALID_ARGUMENT]);
    let code = unsafe { sc_add_word_source(engine, s(b"x"), s(b"arpa"), s(b"words"), s(b"")) };
    assert_eq!(code, SC_INVALID_ARGUMENT);
    assert_eq!(send(engine, &blank_event(99)).0, SC_INVALID_ARGUMENT);
    let mut numpad = blank_event(SC_EVENT_KEY_DOWN);
    numpad.phys = SC_PHYS_NUMPAD;
    numpad.value = 0;
    assert_eq!(send(engine, &numpad).0, SC_INVALID_ARGUMENT);
    assert_eq!(
        unsafe { sc_load_user_data(engine, s(b""), ptr::null()) },
        SC_NULL_ARGUMENT
    );
    assert_eq!(
        unsafe { sc_message(engine, s(b"x"), s(b"[1]"), &mut out) },
        SC_INVALID_ARGUMENT
    );
    let code = unsafe { sc_add_word_source(engine, s(b"nope"), s(b"plain"), s(b"words"), s(b"a")) };
    assert_eq!(code, SC_ERROR);
    assert_eq!(error_ids(engine), [ids::WORD_SOURCE_UNKNOWN_LAYOUT]);
    let (mut major, mut minor, mut patch) = (0, 0, 0);
    assert_eq!(
        unsafe { sc_unicode_version(&mut major, &mut minor, &mut patch) },
        SC_OK
    );
    assert!(major >= 15);
    assert_eq!(
        unsafe { sc_unicode_version(ptr::null_mut(), &mut minor, &mut patch) },
        SC_NULL_ARGUMENT
    );
    unsafe { sc_engine_free(engine) };
    unsafe { sc_engine_free(ptr::null_mut()) };
}

#[test]
fn the_api_works_through_the_abi() {
    let engine = good();
    let keys = [
        ScKeyRect {
            key: s(b"a"),
            rect: ScRect {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        },
        ScKeyRect {
            key: s(b"b"),
            rect: ScRect {
                x: 100.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        },
        ScKeyRect {
            key: s(b"bksp"),
            rect: ScRect {
                x: 200.0,
                y: 0.0,
                width: 100.0,
                height: 100.0,
            },
        },
    ];
    let mut geometry = blank_event(SC_EVENT_SET_GEOMETRY);
    geometry.text = s(b"main");
    geometry.keys = keys.as_ptr();
    geometry.keys_len = keys.len();
    assert_eq!(send(engine, &geometry).0, SC_OK);
    let mut down = blank_event(SC_EVENT_TOUCH_DOWN);
    (down.x, down.y) = (150.0, 50.0);
    let mut up = down;
    (up.kind, up.t) = (SC_EVENT_TOUCH_UP, 10);
    send(engine, &down);
    let (_, actions) = send(engine, &up);
    assert!(
        actions.contains(&(SC_ACTION_COMMIT, "b".to_string())),
        "{actions:?}"
    );

    let mut out = ScStr {
        ptr: ptr::null(),
        len: 0,
    };
    assert_eq!(unsafe { sc_state(engine, &mut out) }, SC_OK);
    let state: Value = serde_json::from_str(&read(out)).expect("state json");
    assert_eq!(state["layout"], "x");
    assert_eq!(state["screen"], "main");
    assert_eq!(unsafe { sc_layout(engine, &mut out) }, SC_OK);
    let layout: Value = serde_json::from_str(&read(out)).expect("layout json");
    assert_eq!(layout["screens"]["main"][2]["action"], "backspace");
    assert_eq!(layout["screens"]["main"][0]["text"], "a");
    assert_eq!(unsafe { sc_layout_info(engine, &mut out) }, SC_OK);
    let info: Value = serde_json::from_str(&read(out)).expect("layout info json");
    assert_eq!(info[0]["id"], "x");
    assert!(info[0]["short_name"].is_string());
    assert!(info[0]["word_sources"].is_array());
    assert_eq!(
        unsafe { sc_backspace_modes(engine, s(b"x"), &mut out) },
        SC_OK
    );
    let modes: Value = serde_json::from_str(&read(out)).expect("modes json");
    assert_eq!(modes[0], "grapheme");
    assert_eq!(unsafe { sc_warnings(engine, &mut out) }, SC_OK);
    assert!(serde_json::from_str::<Value>(&read(out)).is_ok());

    let words = b"ab\t5\nba\t3\naa\t9\n";
    let code = unsafe { sc_add_word_source(engine, s(b"x"), s(b"freq"), s(b"words"), s(words)) };
    assert_eq!(code, SC_OK);
    assert_eq!(
        unsafe { sc_lexicon_complete(engine, s(b"x"), s(b"a"), 5, &mut out) },
        SC_OK
    );
    assert_eq!(read(out), r#"[["aa",9],["ab",5]]"#);
    let mut cache = ScBuffer {
        ptr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };
    assert_eq!(unsafe { sc_compile_lexicon(engine, &mut cache) }, SC_OK);
    let other = good();
    let bytes = unsafe { std::slice::from_raw_parts(cache.ptr, cache.len) };
    assert_eq!(unsafe { sc_load_compiled_lexicon(other, s(bytes)) }, SC_OK);
    unsafe { sc_free_buffer(cache) };
    assert_eq!(
        unsafe { sc_lexicon_complete(other, s(b"x"), s(b""), 1, &mut out) },
        SC_OK
    );
    assert_eq!(read(out), r#"[["aa",9]]"#);

    assert_eq!(
        unsafe { sc_spoken_key_name(engine, s(b"main"), s(b"bksp"), &mut out) },
        SC_OK
    );
    assert_eq!(read(out), "Backspace");
    let args = br#"{"name": "key"}"#;
    let id = ids::FFI_NULL_ARGUMENT.as_bytes();
    assert_eq!(
        unsafe { sc_message(engine, s(id), s(args), &mut out) },
        SC_OK
    );
    assert!(read(out).contains("key"));
    let key = [0u8; SC_USER_DATA_KEY_BYTES];
    assert_eq!(
        unsafe { sc_load_user_data(engine, s(b""), key.as_ptr()) },
        SC_OK
    );
    let mut export = ScBuffer {
        ptr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };
    assert_eq!(unsafe { sc_export_user_data(engine, &mut export) }, SC_OK);
    assert_eq!(export.len, 0);
    unsafe { sc_free_buffer(export) };
    assert_eq!(unsafe { sc_wipe_user_data(engine) }, SC_OK);
    unsafe { sc_engine_free(other) };
    unsafe { sc_engine_free(engine) };
}

#[test]
fn toml_converts_to_json() {
    let mut out = ScBuffer {
        ptr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };
    let toml = b"format_version = 1\n[size]\nlevels = 5\n";
    assert_eq!(unsafe { sc_toml_to_json(s(toml), &mut out) }, SC_OK);
    let text = read(ScStr {
        ptr: out.ptr,
        len: out.len,
    });
    unsafe { sc_free_buffer(out) };
    let value: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value["size"]["levels"], 5);
    let mut out = ScBuffer {
        ptr: ptr::null_mut(),
        len: 0,
        cap: 0,
    };
    assert_eq!(unsafe { sc_toml_to_json(s(b"x = ["), &mut out) }, SC_ERROR);
    let text = read(ScStr {
        ptr: out.ptr,
        len: out.len,
    });
    unsafe { sc_free_buffer(out) };
    assert!(text.contains(ids::TOML_SYNTAX), "{text}");
}

#[test]
fn the_android_hive_places_existing_keys() {
    let hive = swarachakra_core::shell::read_shell_config(HIVE).expect("hive");
    let placement = hive["placement"].as_table().expect("placement");
    assert_eq!(placement.len(), LAYOUT_FILES.len());
    for (id, bytes) in LAYOUT_FILES {
        let layout = swarachakra_core::parse_layout(bytes).expect("layout").value;
        let p = placement[id].as_table().expect("layout placement");
        let symbols = p["symbols_screen"].as_str().expect("symbols screen");
        for (screen, field) in [("main", "main"), (symbols, "symbols")] {
            let keys = &layout.screens[screen];
            let placed = p[field].as_table().expect("slots");
            for key in placed.values() {
                let key = key.as_str().expect("key id");
                assert!(keys.key(key).is_some(), "{id} {screen}: {key}");
            }
            assert_eq!(placed.len(), keys.keys.len(), "{id} {screen}");
        }
    }
}
