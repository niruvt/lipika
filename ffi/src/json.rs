use serde_json::{json, Map, Value};
use swarachakra_core::layout::{
    Array, ArrayMode, ConversionFormat, ConversionSource, Key, KeyAction, Layout, LayoutInfo,
    LongPress, Physical, PhysicalSource, Screen, ScreenReturn, TextDirection, WordFormat, WordRole,
};
use swarachakra_core::lexicon::Lexicon;
use swarachakra_core::pack::Pack;
use swarachakra_core::settings::BackspaceMode;
use swarachakra_core::state::{OpenArray, Placement, State, SuggestionKind};
use swarachakra_core::{Engine, Message, Translations};

pub fn messages(list: &[Message], engine: Option<&Engine>) -> Value {
    let items = list.iter().map(|m| {
        let args: Map<String, Value> = m
            .args
            .iter()
            .map(|(k, v)| ((*k).to_string(), Value::from(v.as_str())))
            .collect();
        let text = match engine {
            Some(e) => e.message(m.id, &m.args),
            None => Translations::new().render(m),
        };
        json!({ "id": m.id, "args": args, "text": text })
    });
    Value::Array(items.collect())
}

pub fn state(s: &State) -> Value {
    let suggestions: Vec<Value> = s
        .suggestions
        .iter()
        .map(|g| {
            let kind = match g.kind {
                SuggestionKind::Completion => "completion",
                SuggestionKind::Suffix => "suffix",
                SuggestionKind::NextWord => "next_word",
                SuggestionKind::Conversion => "conversion",
                SuggestionKind::DeleteChoice => "delete_choice",
            };
            json!({ "text": g.text, "kind": kind })
        })
        .collect();
    json!({
        "layout": s.layout,
        "screen": s.screen,
        "pressed": s.pressed,
        "array": s.array.as_ref().map(open_array),
        "preview": s.preview.as_ref().map(|p| json!({ "prefix": p.prefix, "keys": p.keys })),
        "suggestions": suggestions,
        "emoji_enabled": s.emoji_enabled,
        "layout_count": s.layout_count,
        "emoji": s.emoji.as_ref().map(|e| {
            let emojis: Vec<Value> = e
                .emojis
                .iter()
                .map(|i| json!({ "text": i.text, "name": i.name, "variants": i.variants }))
                .collect();
            json!({
                "loaded": e.loaded,
                "categories": e.categories,
                "category": e.category,
                "emojis": emojis,
                "query": e.query,
                "recents": e.recents,
            })
        }),
        "conversion": s.conversion.as_ref().map(|c| {
            let segments: Vec<Value> = c
                .segments
                .iter()
                .map(|g| json!({ "reading": g.reading, "text": g.text }))
                .collect();
            json!({ "segments": segments, "focus": c.focus })
        }),
    })
}

fn open_array(a: &OpenArray) -> Value {
    let elements: Vec<Value> = a
        .elements
        .iter()
        .map(|r| {
            json!({
                "from_deg": r.from_deg,
                "to_deg": r.to_deg,
                "first": r.first,
                "last": r.last,
                "text": r.text,
                "combining": r.combining,
                "spoken": r.spoken,
            })
        })
        .collect();
    let placement = match a.placement {
        Placement::AtTouch => "at_touch",
        Placement::Moved => "moved",
    };
    json!({
        "key": a.key,
        "highlighted": a.highlighted,
        "elements": elements,
        "center_px": { "x": a.center_px.x, "y": a.center_px.y },
        "placement": placement,
    })
}

pub fn layout(l: &Layout) -> Value {
    let direction = match l.direction {
        TextDirection::Ltr => "ltr",
        TextDirection::Rtl => "rtl",
    };
    let sources: Vec<Value> = l
        .word_sources
        .iter()
        .map(|w| json!({ "file": w.file, "format": format_name(w.format), "role": role_name(w.role) }))
        .collect();
    let arrays: Map<String, Value> = l
        .arrays
        .iter()
        .map(|(id, a)| (id.clone(), array(a)))
        .collect();
    json!({
        "id": l.id,
        "name": l.name,
        "display_names": l.display_names,
        "short_name": l.short_name,
        "script": l.script,
        "direction": direction,
        "swipe_allowed": l.swipe_allowed,
        "backspace": l.backspace.name(),
        "backspace_modes": modes(&l.backspace_modes),
        "word_sources": sources,
        "conversion": l.conversion.as_ref().map(|c| {
            let files: Vec<Value> = c.sources.iter().map(conversion_source).collect();
            json!({ "engine": "table", "sources": files })
        }),
        "languages": l.languages,
        "speech": l.speech,
        "groups": l.groups,
        "preview": l.preview.as_ref().map(|p| json!({ "starts_after": p.starts_after, "keys": p.keys })),
        "arrays": arrays,
        "screens": screens(l.screens.iter()),
        "swipe_screens": l.swipe_screens.as_ref().map(|s| screens(s.iter())),
        "physical": l.physical.as_ref().map(physical),
        "ipa": l.ipa,
    })
}

pub fn layout_info(list: &[LayoutInfo]) -> Value {
    list.iter()
        .map(|l| {
            let sources: Vec<Value> = l
                .word_sources
                .iter()
                .map(|w| json!({ "file": w.file, "format": format_name(w.format), "role": role_name(w.role) }))
                .collect();
            let conversion: Vec<Value> = l.conversion_sources.iter().map(conversion_source).collect();
            json!({
                "id": l.id,
                "name": l.name,
                "display_names": l.display_names,
                "short_name": l.short_name,
                "word_sources": sources,
                "conversion_sources": conversion,
                "affixes": l.affixes,
            })
        })
        .collect()
}

fn conversion_source(s: &ConversionSource) -> Value {
    let format = match s.format {
        ConversionFormat::Table => "table",
        ConversionFormat::Skk => "skk",
        ConversionFormat::LatticeWords => "lattice_words",
        ConversionFormat::LatticeMatrix => "lattice_matrix",
    };
    json!({ "file": s.file, "format": format })
}

pub fn pack(p: &Pack) -> Value {
    let files: Vec<Value> = p
        .files
        .iter()
        .map(|f| json!({ "path": f.path, "role": f.role.name(), "sha256": f.sha256, "licence": f.licence }))
        .collect();
    json!({
        "id": p.id,
        "name": p.name,
        "version": p.version,
        "format": p.format,
        "layouts": p.layouts,
        "files": files,
    })
}

pub fn modes(list: &[BackspaceMode]) -> Value {
    list.iter().map(|m| Value::from(m.name())).collect()
}

pub fn completions(lexicon: Option<&Lexicon>, prefix: &str, limit: usize) -> Value {
    let found = lexicon
        .map(|l| l.complete(prefix, limit))
        .unwrap_or_default();
    found.iter().map(|(w, f)| json!([w, f])).collect()
}

fn screens<'a>(list: impl Iterator<Item = (&'a String, &'a Screen)>) -> Value {
    let map: Map<String, Value> = list
        .map(|(id, s)| (id.clone(), s.keys.iter().map(key).collect()))
        .collect();
    Value::Object(map)
}

fn key(k: &Key) -> Value {
    let opens = k.opens.as_ref().map(|o| {
        let back = match o.return_mode {
            ScreenReturn::AfterOne => "after_one",
            ScreenReturn::Stay => "stay",
            ScreenReturn::Toggle => "toggle",
        };
        json!({ "screen": o.screen, "return": back })
    });
    let long_press = k.long_press.as_ref().map(|p| match p {
        LongPress::Action(a) => json!({ "action": action_name(*a) }),
        LongPress::Lock => json!({ "lock": true }),
        LongPress::Keys(screen) => json!({ "keys": screen }),
    });
    json!({
        "id": k.id,
        "source": k.source,
        "text": k.text(),
        "label": k.label,
        "combining": k.combining,
        "array": k.array.as_ref().map(array),
        "swipeable": k.swipeable,
        "opens": opens,
        "action": k.action.map(action_name),
        "long_press": long_press,
    })
}

fn array(a: &Array) -> Value {
    let mode = match a.mode {
        ArrayMode::Replace => "replace",
        ArrayMode::Append => "append",
    };
    json!({ "mode": mode, "elements": a.elements })
}

fn physical(p: &Physical) -> Value {
    let source = match p.source {
        PhysicalSource::Os => "os",
        PhysicalSource::Map => "map",
    };
    json!({ "source": source, "map": p.map })
}

fn action_name(a: KeyAction) -> &'static str {
    match a {
        KeyAction::Backspace => "backspace",
        KeyAction::Enter => "enter",
        KeyAction::Space => "space",
        KeyAction::NextLayout => "next_layout",
        KeyAction::PreviousLayout => "previous_layout",
        KeyAction::NextInputMethod => "next_input_method",
        KeyAction::Layouts => "layouts",
        KeyAction::Hide => "hide",
        KeyAction::Emoji => "emoji",
    }
}

fn format_name(f: WordFormat) -> &'static str {
    match f {
        WordFormat::Plain => "plain",
        WordFormat::Freq => "freq",
        WordFormat::Hunspell => "hunspell",
        WordFormat::Aosp => "aosp",
        WordFormat::Wordnet => "wordnet",
        WordFormat::Corpus => "corpus",
        WordFormat::Ngram => "ngram",
    }
}

fn role_name(r: WordRole) -> &'static str {
    match r {
        WordRole::Words => "words",
        WordRole::Suffixes => "suffixes",
        WordRole::Ngrams => "ngrams",
        WordRole::Affixes => "affixes",
    }
}
