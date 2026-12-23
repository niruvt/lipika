# Swarachakra Core: Specification v1.0

Scope: the **core only**, a Rust library with no knowledge of any operating system. Platform shells (Android, Linux, iOS, …) come later and do not affect this document.

Priority of platforms (for context only): libre Android (AOSP-based, GrapheneOS, LineageOS, Replicant) and Linux first; proprietary platforms are a plus and may never cost performance on free platforms.

---

## 1. Ground rules

1. **No I/O.** No file access, network, threads, clock or global state. The shell passes in bytes, events and timestamps; the core returns actions and bytes to store. Only exception: random numbers for encryption come from the `getrandom` crate.
2. **Deterministic.** The same events with the same timestamps always produce the same actions.
3. **Never crashes the host.** Every C ABI function catches panics, returns an error code and resets the engine to a safe state.
4. **Bounded resources.** Every input has a documented size limit (§11).
5. **Licence: GPL-3.0-or-later.** Every dependency must be GPLv3-compatible (MIT, BSD, Apache-2.0, Unicode-3.0, …). `cargo-deny` enforces a licence allowlist and checks security advisories in CI.
6. **Pinned toolchain.** Rust **1.100.1**, pinned in `rust-toolchain.toml`; fixed edition. Bumped only by a decision in the discussion session.
7. **Unicode policy.** The keyboard always follows the **latest Unicode standard** and uses Unicode's default behaviour. Anything different is only ever a **user override**; the user-facing mechanism for overrides is decided at the UI stage. Nothing legacy is provided. Unicode data and segmentation dependencies are updated with every Unicode release; the core exposes `unicode_version()`.
8. **No visuals in the core.** The core holds logic and state. Drawing, sizes, colours and positions belong to the shell; the core only consumes the geometry the shell reports.
9. **Everything user-facing is translatable.** The code, identifiers and developer documentation are English. Every string a user can see (keyboard, terminal, settings, errors) comes from a translation catalog (§10).

## 2. Repository layout

```
swarachakra/
  Cargo.toml              # workspace
  rust-toolchain.toml
  deny.toml               # cargo-deny: licences + advisories
  core/                   # crate: swarachakra-core (no unsafe)
    src/
      lib.rs
      layout/             # TOML parsing + validation → Layout model
      settings.rs         # user settings TOML → Settings model
      engine/             # state machine: Event → Vec<Action>
        touch.rs          # taps, screens
        chakra.rs         # chakra selection (touch), moved chakras
        physical.rs       # physical keyboard, arrows, numpad, chords
        swipe.rs          # swipe path capture
      swipe_decode/       # path → word candidates
      lexicon/            # merged word store, prefix search, suffixes, n-grams
        formats/          # one reader per word-list format
      learn/              # encrypted user store
      text.rs             # NFC, segmentation, backspace modes
      i18n.rs             # message catalog, locale fallback
      state.rs            # logical state exposed to shells
    tests/                # acceptance tests (§13)
  ffi/                    # crate: swarachakra-ffi (cdylib + staticlib)
    include/swarachakra.h # generated once by cbindgen, committed, CI-checked
  i18n/
    en/core.ftl           # English source catalog
  layouts/                # test fixtures: mr.toml, en.toml, ur.toml
  docs/
```

## 3. Layout file (TOML)

### 3.1 Rules
- `format_version` is required; unknown versions are refused.
- A screen lists its keys in `keys = [ … ]`. An entry is either **literal text** (a key that types that text) or **`@id`**, a reference to a `[key.id]` table. Every `@id` needs its own `[key.id]` table. A lone `@` is ordinary text; an empty entry `""` is rejected.
- **Key IDs.** Every key has an ID: a literal key's ID is its text (`ന`), a `[key.id]` key's ID is `id` (`chillu`, `bksp`). IDs are unique within a screen. **An ID only identifies a key; it never decides placement.** The same ID may appear on several screens at different places (e.g. `.` on main and on symbols). Shells, settings and tests refer to keys only by ID. **IDs and screen names are written in the layout's own language** once a native speaker has confirmed them; until then they stay in English (quoted TOML keys: `[key."ചില്ല്"]`, `[screen."नुक्ता"]`, `"@ऱ्य"`). Only `main` (required screen) and the shared action keys (`bksp`, `space`, `enter`, `shift`, `globe`, `emoji`, …), which are the same in every layout, keep neutral names.
- A layout file may start with a top-level `version = N` (its pack's version, §3.1g); the core ignores it.
- `[layout]` requires `id`, `name` and `script`; `direction` defaults to `ltr`. Optional `short_name`: the layout's representative text, shown wherever a shell needs a small sign for the layout (e.g. the emoji screen's key back to this layout). Default: the first akshara of `name` (the first grapheme cluster for scripts without aksharas), e.g. हिन्दी → हि, मराठी → म, മലയാളം → മ. Latin-script layouts set it explicitly with the language, e.g. `short_name = "En"` (later `De`, `Fr`, `Es`). At most 3 grapheme clusters (validator).
- Every arrangement (`screen.*` and, if present, `swipe_screen.*`) needs a screen named `main`.
- A key's `opens` target must exist in every arrangement that uses the key.
- Attribute precedence: `[key.id]` > screen-level attributes > `[defaults]`. When no level sets it, `swipeable` defaults to `true`.
- All text is NFC-normalized on load (ICU4X `icu_normalizer`, see §6).
- **Swipe is a global switch.** When the user enables swipe and the layout has `swipe_allowed = true`: `swipe_screen.*` is used if present, else `screen.*`; all `array` attributes are ignored (both features use the same gestures).
- **No visual elements in layout files.** A layout says only what keys exist and what they do. There are no rows, no order and no gaps: a screen's `keys` list is an unordered set. Placement, sizes, colours, shapes and styles (hive or rectangle) belong to the shell's **geometry file**, keyed by screen and key ID (shell stage), e.g. "move `chillu` slightly left". A key absent from a screen (e.g. dropped by a generated screen) simply **does not exist** there: no key, no outline, nothing drawn, and touching that spot does nothing. The other keys keep their places. `label` stays: it is content (what the key shows), passed through to the shell.
- Each layout declares its own backspace mode with `backspace` in `[layout]` (optional; when absent, the default from Unicode data applies, §6.1). The validator rejects a layout that declares `grapheme` where Unicode does not keep its conjuncts together. There is no global backspace setting.

### 3.1a Arrays
- A key may have an **array**: an ordered list of 2–12 **elements**, the related outputs the key can give besides its own text. Its length is its count; there is no separate count field.
- The array is behaviour only. How elements are reached is the shell's business: a touch shell shows them as a wheel (the **chakra**), one element per direction; another shell may show a list and pick an element by its number (`PickElement`, §5.1). Every shell uses the same elements in the same order.
- An element may be **empty** (`""`): it types nothing. It keeps the other elements at their positions (a wheel keeps every other element in its direction, e.g. Japanese や: `["や","","ゆ","","よ"]`, so letters stay where muscle memory expects them); a list shell skips it. The core reports runs of consecutive empty elements as one merged empty range.
- `mode` decides what an element types: `replace` (the element's text instead of the key's text) or `append` (the key's text followed by the element's text). **Default: `replace`.** The mode can be set on a template or on a key; the key wins.
- Arrays are defined as shared **templates** (`[array.name]`, used by many keys) or **inline** on one key (`array = { … }`). Both have the same fields: `elements` (the list) and optional `mode`. A key's `array` attribute is a template name, an inline table, a plain list (shorthand for `{ elements = [ … ] }`), or `false`; `array = true` is invalid.
- **Wheel angles are shell data.** For wheel shells, element `i` points at `start_angle + i × 360 / n` (n = array length), clockwise, 0° = up, each covering an equal slice. `start_angle` (default 0, per layout with per-key overrides) and the compass tie-break table for physical keys live in the shell's geometry file and reach the core through `SetWheel` (§5.1). A tap without a swipe always types the key's own text. The original Swarachakra's 10-element wheel has element 0 straight up and element 5 straight down (`start_angle = 0`).
- No consistency warning between arrays: the counts are visible in the file, and different counts may be intended (e.g. Malayalam's 12-element എ beside 10-element matras).
- Rafar, trakar, nukta and similar forms are ordinary **screens** whose keys are the combined forms (क्र, र्क, क़ …), opened by a key with `opens`. They act forwards only; nothing changes text already typed.

### 3.1b Groups, generated screens, preview, long-press
- **Groups.** `[groups]` names sets of key texts: `consonants = ["क","ख", …]`. Group expressions combine names with `+` and `-`, left to right: `"$consonants - $ra"`. Unknown names are rejected.
- **Generated screens.** Instead of `keys`, a screen may say `generate = { base = "main", keys = "<group expression>", prefix = "…", suffix = "…", map = { "<base key text>" = "<new text>", … }, others = "keep" | "drop" }`. The base screen is copied. Every key whose text is in the group becomes `prefix + text + suffix`; every key named in `map` types its mapped text instead. Every key of a generated screen has its own ID (from its own text) and keeps its base key's array and mode. **Same place only by explicit mapping:** each key records its **source**, the base key it was made from (the `map` entry's left side, the group key it was built from, or the unchanged key it copies); `layout()` reports it, and the shell draws the key where its source is on the base screen. Added keys (`add`) have no source; the geometry file places them. Unchanged keys are kept (`keep`) or left out (`drop`: they disappear completely, see §3.1). With `drop`, only plain text keys are left out: keys with an `action` or `opens` (backspace, enter, space, shift, emoji, screen keys) are always kept. A generated screen may also **add** keys that the base screen lacks: `add = [ … ]`, written like `keys` (e.g. the bare nukta `"@़"` on a nukta screen); the shell's geometry file places them. At least one of `prefix`, `suffix`, `transform` (§3.1d), `map` or `add` is required; a `map` entry must name a key on the base screen (with `elements = true`, also an element of a key's `replace` array); an added key's ID must not already be on the generated screen. A generated screen may also set screen-level attributes (`array`, `swipeable`); they apply to its changed keys only (e.g. `array = false` on the chillu screen). A `map` value written `"@id"` places that `[key.id]` table, with its own text and attributes, at the base key's ID (e.g. the bare nukta sign at the त्र place: `map = { "त्र" = "@़" }`). A `map` key may also name a function key by its ID (e.g. `map = { "拗音" = "@拗音濁" }`, so the 拗音 key of a 濁点 screen opens the 拗音+濁点 screen). **`elements = true`:** `prefix`, `suffix` and `map` also change the elements of the changed keys' `replace` arrays (an `append` array already extends the key's text). **`compose = true`:** a change is made only where the result composes into one character under NFC (か + U+3099 → が, は + U+309A → ぱ); a key with no composing text is dropped, non-composing elements become empty, and a key whose own text does not compose but some element does keeps an empty own text (a tap types nothing; e.g. あ on a 濁点 screen keeps only ゔ). The base may itself be a generated screen (chains are resolved in order; a cycle is rejected; a key built from a key that already has a source takes over that source, so every source names a key of a written screen). A screen is either written by hand or generated, never both. Examples: trakar = `{ base = "main", keys = "$consonants - $ra", suffix = "्र", others = "keep" }`; Malayalam chillus (`[screen."ചില്ല്"]`) = `{ base = "main", map = { "ന" = "ൻ", "ര" = "ർ", … }, others = "drop" }`.
- **Preview.** A layout may have one `[preview]` table: `starts_after = ["…", …]` (one or more triggers) and `keys = "<group expression>"`. The preview starts when the text just typed ends with a trigger; while it lasts, `state()` reports its **prefix** (everything typed since it started) and its key group, and the shell shows the prefix before those keys' labels. Each further output that also ends with a trigger extends the prefix (क् → क्ष्); any other output, any action key or any `Context` change ends it. Preview only: what is typed never changes. Within `starts_after`, a trigger equal to, or the ending of, another is **rejected** as redundant (e.g. `्` with `र्`), so the author must clean it up. A genuinely different kind of preview would be a new field, designed when needed. Example (halant): `[preview] starts_after = ["्"] keys = "$consonants"`.
- **Long-press.** A key may have one `long_press`: `{ action = "<action>" }` (e.g. `layouts`, which emits `ShowLayouts`; `next_input_method`); `{ lock = true }` for a key with `opens`: opens its screen and keeps it until that key is pressed again (shift, nukta); or `{ keys = ["…", …] }`: a one-key page of these keys. Long-press fires after `long_press_ms` without leaving the dead zone, and **never on a key whose chakra is open**. Long-press for Indic keys is still to be designed; the mechanism is general.

### 3.1c Master file and layout order
- A master file lists the layout files in their default order:
```toml
format_version = 1
layouts = ["marathi.toml", "hindi.toml", "malayalam.toml", "bangla.toml", "latin.toml"]
emoji = true                        # emoji screen on or off by default
```
- The engine is created from the master file plus the bytes of every **installed** layout (bundled with the app or from packs, §3.1g); the master's `layouts` list (optional) only gives the default order of layouts it names, an entry naming the layout whose `id` equals the entry or the entry without `.toml` (`marathi.toml` names `marathi`); entries naming no installed layout are ignored, and installed layouts it does not name follow in id order; layout `id`s must be unique. User settings `layout_order` and `enabled` (lists of layout ids, edited by the front ends) override the master's order; layouts missing from `layout_order` follow at the end in master order; unknown ids are ignored with a warning. `next_layout` cycles through the enabled layouts in that order. At least one layout must be enabled.

### 3.1g Language packs
- Layouts and their data are distributed as **packs**, one file per language (`<id>.chakra`), so an app installs only what its user wants. The app itself carries only what it needs to work alone (on Android: the English `En` layout and its word list, the UI translations, the speech names).
- A pack is a zip file holding `pack.toml`, `pack.sig` and the pack's files. `pack.toml`:
```toml
id = "marathi"                       # unique pack id
name = "मराठी"                        # native name, for the pack list
version = 3                          # integer, raised on every change
format = 1                           # layout format version the pack is written for
[[file]]
path = "marathi.toml"
role = "layout"                      # layout | placement | words | affixes | conversion | emoji_list | emoji_names | notice
sha256 = "…"
licence = "GPL-3.0-or-later"         # SPDX expression of this file
```
- `pack.sig` is an Ed25519 signature of the exact bytes of `pack.toml`, stored as 96 bytes: the signer's 32-byte public key, then the 64-byte signature (so an unknown key and a bad signature are told apart). File paths are plain names (letters, digits, `.`, `_`, `-`; no folders). Shells pass the trusted public keys (built into the app) to the core; the private key is held only by the project's CI.
- Core interface (pure, no I/O): `check_pack(manifest, signature, [(path, bytes)…], trusted_keys)` checks the signature, every file's hash, that the files are exactly those listed, that `format` is not newer than the core's `LAYOUT_FORMAT`, and validates every layout (§3.5); it returns the pack's id, version, name, layouts and files by role, or an error naming what failed. Shells unzip and store; they never trust a pack the core has not accepted.
- The emoji pack (`role = emoji_list`) supplies the emoji list and the English names (§3.1f); without it, the shell treats the emoji screen as disabled. Each language pack carries its own language's emoji names (`role = emoji_names`, e.g. `imported/names-mr.tsv.gz` in the Marathi pack). The shell passes a pack's names to the core **only while at least one of its layouts is enabled** (plus English and the UI locale), so a pack that is installed but switched off costs nothing in search. A pack without an emoji names file is normal: no error, no warning, its language is simply not searchable.
- `role = placement`: shell data for one platform, e.g. `android.toml` (where each key of each screen sits); the core only checks that it parses as TOML and carries the pack's version.
- **Pack sources** (the folder `packs/<id>/` in the repository, from which CI builds the `.chakra` file):
  - `pack.toml` (hand-written source form): `id` (same as the folder), `name`, `version`, default `licence` for the hand-written files, and one `[[imported]]` table per imported file: `path`, `licence`, `source` (where it came from, with version or commit), optional `notes`.
  - Files at the top of the folder are **hand-written**: the layout(s) (`layout.toml`, or `layout-<variant>.toml` for several), shell placements (`android.toml`, later `linux.toml`, …) and any other file the contributor wrote. Each carries the pack's version: TOML files a top-level `version = N`, other text files a first line `# version = N`. All must equal `pack.toml`'s `version`.
  - Files under `imported/` are taken verbatim or converted by a script from outside data (dictionaries, CLDR emoji names, licence notices). They carry no version, keep any name, and must each be listed in `pack.toml` with licence and source.
  - Names of hand-written files and folders: lowercase letters, hyphens and one extension dot only; no capitals, underscores, spaces or digits.
  - The builder writes the signed manifest from this source (adding roles and SHA-256) and refuses to build a pack that breaks any of these rules.
- Packs are installed, updated (a higher `version` replaces a lower one) and removed by the shell; learning data stays keyed by layout id and survives an update or reinstall.

### 3.1d Unicode-driven layout features
All data below comes from ICU4X / CLDR (Unicode-3.0 licence, GPLv3-compatible).
- **Case transform.** A generated screen may use `transform = "uppercase" | "lowercase" | "titlecase"` instead of (or with) `prefix`/`suffix`. Keys are transformed with Unicode full case mapping (e.g. ß → SS, ﬁ → FI); keys whose text has no case are kept. Typical use: the shift screen of any cased script (Latin, Greek, Cyrillic, Armenian, Georgian, …) is generated from `main`.
- **Coverage check.** Optional `[layout] languages = ["mr", "hi", …]` (BCP-47). For each, CLDR's main exemplar characters that no key, array element or generated screen can type give a **warning** (e.g. "this layout can't type ळ for mr"). Without `languages`, no coverage check.
- **Combining marks.** `layout()` and `state()` flag every label that starts with a combining mark (`General_Category` Mn, Mc, Me), so every shell can draw it on a dotted circle ◌ (U+25CC), e.g. ◌ि.
- **Spoken names.** Every key, array element and action has a spoken name for screen readers, exposed by `layout()` and `state()` in the UI locale. By default the spoken name is **the output itself** (क for the key, कि for its ि element), pronounced by the screen reader's voice. The layout's optional `[speech.<locale>]` table overrides any entry. Only outputs a voice cannot pronounce (text made only of combining marks and invisible characters, i.e. General_Category Mn/Mc/Me or Default_Ignorable_Code_Point, such as ZWJ/ZWNJ) fall back to CLDR annotations, then the Unicode character name; symbols are spoken as themselves. Actions use their message IDs. CLDR data is added by the user.
- **Hangul.** Conjoining jamo typed one by one are composed into syllables by the NFC normalization already applied to all output (ᄒ + ᅡ + ᆫ = 한), so Korean layouts need no special code.

### 3.1e Conversion engines (Chinese, Japanese, and similar)
- A layout may declare `conversion = { engine = "<name>", sources = [ { file = "…", format = "…" } ] }`.
- With conversion active, keys type into a **reading** shown with `SetComposing`; the engine returns **candidates**, shown in the suggestion bar (kind `Conversion`); picking one commits it and clears the reading; backspace edits the reading first; space or enter follow the engine's rules (default: space picks the first candidate, enter commits the reading as typed).
- Engines sit behind one core interface (reading in, candidates out, optional learning through the encrypted store). Built in: `table` (reading → candidates from a TSV file, `reading<TAB>candidate<TAB>frequency`, or SKK files), enough for table-based methods; and `lattice` (J1), whole-phrase conversion: the reading is covered by a lattice of dictionary words (sources `lattice_words`: `# chakra-lattice 1`, then `reading<TAB>surface<TAB>connection id<TAB>word cost<TAB>c|f` for content or functional words; `lattice_matrix`: `# chakra-matrix <rows> <cols>`, then one line of connection costs per row; plus optional `table`/SKK sources as extra words) and the cheapest path by word and connection costs is cut into **segments** (a content word with the functional words after it). With a `lattice` engine, space starts the conversion (the reading shown as the converted phrase), then picks the focused segment's next candidate; the suggestion bar holds the focused segment's candidates; picking one sets it and moves the focus on (on the last segment it commits the phrase); events `ConversionFocus { forward }` and `ConversionResize { grow }` move the focus or make the focused segment one character shorter or longer (the rest is cut again); enter commits the phrase; backspace returns to the reading; typing commits the phrase and starts a new reading. `state().conversion` lists the segments (reading, text) and the focus. Choices other than the first are learned (per segment reading and text, in the encrypted store, when learning is allowed) and promoted next time. Other engines (e.g. Rime, Mozc) may be added later behind the same interface; a layout naming an engine that is not built in is **rejected** with a message.
- Transliteration input (typing one script to get another) is **not supported**, for any script.

### 3.1f Emoji screen
- The master file has `emoji = true | false` (default `true`); the user setting `emoji` overrides it, edited by the front ends.
- When enabled, an `action = "emoji"` key opens a built-in emoji screen, not tied to any layout: categories and order from Unicode's emoji data; skin-tone and other variants by long-press; recently used emojis, kept only in the encrypted store and only when learning is on; **search**: while the search box is active, typed keys go into the screen's query (reported in `state()`), not to the app, and results come from CLDR emoji names in the UI locale. Emoji sequences are single graphemes for backspace.
- When disabled, `emoji` keys are hidden from `state()` (`state().emoji_enabled` is false; shells hide keys whose action is `emoji`).
- Likewise, keys whose action is `next_layout` or `previous_layout` are hidden from `state()` while fewer than two layouts are enabled (`state().layout_count`).
- Engine interface: `add_emoji_list(bytes)` (Unicode's `emoji-test.txt`, fully-qualified forms only; `name: qualifier` entries following their base become its variants; the `Component` group is no category) and `add_emoji_names(locale, bytes)` (TSV `emoji<TAB>name<TAB>keyword | keyword`, from CLDR annotations). Events `PickEmoji { text, t }` (the base or a variant), `EmojiSearch { active }`, `CloseEmoji` (`EmojiCategory` is removed: the screen is one continuous list, so choosing a category is only the shell scrolling). `emoji_all()`: every category in Unicode order with its emojis and their variants, asked for once by the shell after the data is loaded and kept by it. `state().emoji`: whether the data is loaded, the query, up to 64 search results with their variants and names, and up to 32 recents; it no longer carries a category's emojis. Search matches in **every loaded names locale** (the UI locale, English and the languages of installed packs), so with English and Marathi names loaded both `smile` and `स्मित` find the same emoji; a result shows its name in the UI locale, else in the locale that matched. Name prefixes first, then keyword prefixes, then name substrings. While searching, enter ends the search.
- Data: Unicode's emoji list and CLDR emoji annotations (Unicode-3.0), added by the user and passed in by the shell like word sources. The shell may pass them in at any time, e.g. only when the emoji screen first opens; until then `state().emoji.loaded` is false and the screen has no categories.

### 3.2 Example: Marathi (chakra only)

```toml
format_version = 1

[layout]
id = "mr"
name = "मराठी"                                  # native name
display_names = { en = "Marathi" }              # optional, per UI locale
script = "Deva"                                 # ISO 15924
direction = "ltr"
swipe_allowed = false
word_sources = [                                # relative to the layout file; the shell reads the bytes
  { file = "mr-words.tsv",    format = "freq",  role = "words" },
  { file = "mr-suffixes.tsv", format = "freq",  role = "suffixes" },
  { file = "mr-bigrams.tsv",  format = "ngram", role = "ngrams" },
]

[defaults]
array = "deva_matras"
swipeable = true

[array.deva_matras]                             # shared by all consonants; 10 elements
mode = "append"                                 # consonant + element text
elements = ["्","ा","ि","ी","ु","ू","े","ै","ो","ौ"]   # placeholder order; real one from the original project

[key.a]
label = "अ"
array = ["","आ","इ","ई","उ","ऊ","ए","ऐ","ओ","औ"]     # shorthand list; 10 elements, empty where halant sits; mode defaults to replace

[key.dquote]
label = "\""
array = ["”","“"]                              # 2 elements; a wheel shell with start_angle 90 puts ” right, “ left

[key.nukta]
label = "़"
array = false
opens = { screen = "nukta" }   # return: after_one (default) | stay | toggle

[key.trakar]
label = "्र"
array = false
opens = { screen = "trakar" }

[key.rafar]
label = "र्"
array = false
opens = { screen = "rafar" }

[key.bksp]
action = "backspace"      # backspace | enter | space | next_layout | previous_layout | next_input_method | hide
array = false
swipeable = false
# no label → the shell uses the translatable default label for this action

[key.space]
action = "space"
array = false
swipeable = false

[key.enter]
action = "enter"
array = false
swipeable = false

[screen.main]                                     # unordered; placement is the shell's (geometry file, by key ID)
keys = ["@a","क","ख","ग","घ","ङ","च","छ","ज","झ",   # no vowel keys: vowels come from अ's array
        "@nukta","@trakar","@rafar","@dquote","@space","@bksp","@enter"]

[screen.nukta]
generate = { base = "main", map = { "क" = "क़", "ख" = "ख़", "ग" = "ग़", "ज" = "ज़" }, others = "drop" }   # …each keeps its array

[screen.trakar]
generate = { base = "main", keys = "$consonants - $ra", suffix = "्र", others = "keep" }

[screen.rafar]
generate = { base = "main", keys = "$consonants", prefix = "र्", others = "keep" }

[physical]
source = "map"            # "os" = characters from the OS keyboard layout; "map" = W3C UI Events `code` names
map = { KeyK = "क", KeyG = "ग" }                 # …

[ipa]                     # optional; omitting it changes nothing
"क"  = "k"
"च"  = ["ʧ", "ʦ"]          # several realizations allowed
"का" = "kaː"
```

### 3.3 Example: Urdu (both modes)
Same structure with `swipe_allowed = true`; chakra-mode arrangement in `screen.*`, swipe-mode arrangement in `swipe_screen.*`.

### 3.4 IPA
- Maps any output text (literal key, array element, or combined output) to one IPA string or an array.
- Validator checks only: non-empty strings within size limits. An entry for text not present in the layout is a **warning**, never an error.
- The core exposes IPA through `layout()` and does not otherwise use it. A layout without `[ipa]` behaves identically.

### 3.5 Validator
**Rejects:** unknown fields; missing required `[layout]` fields; an arrangement without a `main` screen; undefined `@id`, screen or array template; the old names `ring`, `chakra`, `directions`, `start_angle` (unknown fields); duplicate key IDs on one screen; a `map` entry naming no key on the base screen; an `add` entry whose ID is already on the generated screen; an `opens` target missing from an arrangement that uses the key; `array = true`; empty entries `""`; unknown group names; a screen both written and generated; a generated screen without `prefix`, `suffix`, `transform`, `map` or `add`; `long_press = { lock = true }` on a key without `opens`, or whose key does not appear on the screen it opens (a locked screen is left only by pressing that key again); redundant preview triggers (one equal to, or the ending of, another); duplicate layout ids in the master file; an array with fewer than 2 or more than 12 elements, or with every element empty; empty screens; invalid enum values; settings values out of range; files over the size limit.
**Warns:** IPA for absent text.
All messages are message IDs with arguments (§10).

## 4. User settings file (TOML, separate from layouts)

Layouts are shared; settings belong to the user. Every privacy feature is **opt-in and off by default**.

```toml
format_version = 1

[global]
ui_locales = ["mr", "en"]           # fallback chain for translated messages; default: empty (English only)
layout_order = ["deva", "latn"]     # layout ids; overrides the master file's order
emoji = true                        # overrides the master file's emoji switch
enabled = ["deva", "latn"]          # layout ids shown by next_layout; default: all
long_press_ms = 400                 # range 200–1500
incognito = false
chord_window_ms = 50                # 20–150
dead_zone = 0.25                    # fraction of chakra radius, range 0–0.9
hysteresis = 0.10                   # fraction of chakra radius (moved chakras), range 0–0.5
backspace_repeat_escalation = false # global switch; works with any backspace mode
backspace_quick_ms = 300            # §6.3: taps closer than this count as a quick series; range 100–1000

[layout.mr]
learning = false                    # opt-in
suggestions = false                 # opt-in; works from dictionaries even with learning off
swipe = false                       # ignored when swipe_allowed = false
# backspace = "peel"                # optional per-layout user override (no global backspace setting)
```

## 5. Engine API

### 5.1 Events (shell → core)
All timestamps `t` are monotonic milliseconds supplied by the shell.

```rust
enum Event {
  SetGeometry {
    screen: ScreenId,
    keyboard_rect: RectPx,              // the keyboard area
    optical_center: PointPx,            // where moved chakras are drawn (shell decides)
    keys: Vec<(KeyId, RectPx)>,         // by key ID; used for hit-testing and swipe decoding only
    chakra_radius_px: f32,
  },
  SetWheel {                            // wheel shells only; absent → start_angle 0, no overrides
    start_angle: f32,                   // layout default, degrees
    per_key: Vec<(KeyId, f32)>,         // start_angle overrides
    compass: Vec<(KeyId, Compass)>,     // element index for N / W / S / E (physical keys), overriding nearest-angle
    share_empty: Vec<KeyId>,            // keys whose empty elements give their angle to their neighbours (§7.2)
  },
  PickElement { key: KeyId, index: u8, t: u64 },     // list shells: commit element `index` of the key's array by its mode
  TouchDown   { id: u32, x: f32, y: f32, t: u64 },   // mouse drag uses these too
  TouchMove   { id: u32, x: f32, y: f32, t: u64 },
  TouchUp     { id: u32, x: f32, y: f32, t: u64 },
  TouchCancel { id: u32, t: u64 },
  KeyDown { key: PhysKey, mods: Mods, repeat: bool, t: u64 },
  KeyUp   { key: PhysKey, mods: Mods, t: u64 },
  Timer { t: u64 },                                   // fired by the shell when requested
  Context { field: FieldInfo, before_cursor: String, has_selection: bool },// ≤ 256 chars; has_selection: the app has selected text
  PickSuggestion { index: u8, t: u64 },              // replaces the current word with the suggestion, followed by a provisional space (§9.2)
  Dismiss { t: u64 },                                 // close the current choice list unchanged (generic)
  SelectLayout { id: String },                        // switch straight to an enabled layout (the shell's layout list); an unknown or disabled id changes nothing
}

enum PhysKey {
  Code(String),        // W3C `code` name, e.g. "KeyK" (source = "map")
  Char(char),          // from the OS layout (source = "os")
  Arrow(Dir4), Numpad(u8 /*1–9*/), Enter, Space, Escape, Backspace, Other,
}
struct Mods { ctrl: bool, alt: bool, shift: bool, meta: bool }
struct FieldInfo {
  purpose: Normal | Password | Number | Phone | Email | Url,
  no_learning: bool,   // Android flag; Wayland / IBus hints
}
```

### 5.2 Actions (core → shell)

```rust
enum Action {
  Commit(String),
  SetComposing(String),        // physical-keyboard chakra only
  FinishComposing,
  DeleteBefore(String),        // exact text to delete; the shell converts to its own unit
  DeleteSelection,             // delete the app's selected text (backspace with a selection)
                               // (UTF-16 on Android, bytes on Wayland, per-character on iOS)
  PassThrough,                 // key not handled; shell forwards it to the app
  StateChanged,                // shell should read state() again
  RequestTimer { at: u64 },
  Feedback(KeyTap | ChakraSelect | SwipeFailed | Error),
  SaveUserData(Vec<u8>),       // encrypted blob for the shell to store
  NextLayout, NextInputMethod, Hide,
  ShowLayouts,                 // show the list of enabled layouts (the shell answers with SelectLayout or its system picker)
}
```

### 5.3 `state()`: logical state only
- active layout id, active screen id, pressed key
- active preview (if any): its prefix and key group
- open array: key, its elements with their text (consecutive empty elements merged into one range), highlighted element (or none); for wheel shells also `center_px`, `placement: AtTouch | Moved` and each element's angle range (from `SetWheel`)
- suggestions, ranked (at most 16, or 64 conversion candidates), each with kind `Completion | Suffix | NextWord | Conversion | DeleteChoice`; the shell shows as many as fit its width A `DeleteChoice` list (§6.3) replaces all other suggestions while it is open; the shell decides how to show it (a screen, a popup, a bar).

### 5.4 Other calls
- `check_pack(…)` (§3.1g)
- `Engine::new(master_bytes, [layout_bytes…], settings_bytes)`; the engine switches layouts itself
- `backspace_modes(layout_id)`: the modes available for that layout's script, default first (§6.1)
- `layout()`: read-only parsed layout (keys, screens, arrays, each generated key's source, hints, IPA, display names, `short_name`); shells never parse TOML
- `layout_info()`: the header of every loaded layout (id, name, display names, `short_name`, word sources, conversion sources, inflection affix file), so a shell needs no second parse to find which data files to pass in
- `add_conversion_source(layout_id, bytes)`: a `table` source (`reading<TAB>candidate<TAB>frequency`) for a layout that declares `conversion`
- `add_word_source(layout_id, format, role, bytes)`: adds a source to that layout's lexicon; `lexicon(layout_id)` gives read-only access (frequencies, prefix completion)
- `add_speech_source(locale, bytes)`: spoken-name data for the fallbacks of §3.1d, one TSV per locale (`output<TAB>name` per line, `#` comments); CLDR annotations under their locale, Unicode character names under `und`. `spoken_name(output)` and `spoken_key_name(screen, key)` return names in the UI locale; `state()` gives each open element's spoken name.
- `compile_lexicon() -> bytes`, `load_compiled_lexicon(bytes)`: startup cache for slow devices; a cache holds the lexicons of the engine that compiled it, and loading one replaces only those layouts' lexicons, so a shell may keep one cache per layout and load several
- `load_user_data(blob, key: [u8; 32])`, `export_user_data() -> TSV` (explicit user request only), `wipe_user_data()`
- `load_translations(locale, ftl_bytes)`, `message(id, args) -> String` (§10)
- `unicode_version()`

## 6. Text handling and backspace

- All output is NFC-normalized.
- Word boundaries for scripts written without spaces (Thai, Lao, Khmer, Burmese) use the ICU4X word segmenter's LSTM data (Unicode-3.0; `WordSegmenter::new_lstm`, which uses no dictionary). The Chinese/Japanese dictionary stays **disabled** until the licence of its third-party sources (notably IPADIC) is confirmed GPLv3-compatible.
- Segmentation follows the latest UAX #29. Recommended implementation: **ICU4X** (`icu_segmenter`, `icu_properties`, `icu_normalizer`; Unicode-3.0 licence, maintained by the Unicode Consortium, tracks the latest Unicode). Claude Code verifies availability of each needed property before relying on it. Normalization also uses ICU4X (`icu_normalizer`), so all Unicode behaviour comes from one source and one Unicode version; milestone 3 replaces the `unicode-normalization` crate used in milestone 1.
- The core computes **what** to delete from `before_cursor` and returns `DeleteBefore(text)`; shells never count characters.
- **Selection:** when the last `Context` reports `has_selection`, backspace (in every mode) emits `DeleteSelection` instead and deletes nothing else; the selection is gone, so a held backspace continues as normal backspace from the next repeat. Typing over a selection needs nothing special: the app replaces it on `Commit`, and the shell sends a fresh `Context`.
- **Composing with the text before the cursor:** if the last grapheme cluster before the cursor and the new output compose under NFC into fewer code points (가 + ᆨ → 각, か + U+3099 → が), the core emits `DeleteBefore(cluster)` then `Commit(composed)`, so the app holds the composed text.
- **Text mirror.** The core keeps its own copy of the text before the cursor and updates it after every `Commit` and `DeleteBefore` it emits. Every `Context` event from the shell replaces the copy: the shell is the authority. If the copy is empty while the shell may still have more text, the core deletes nothing until the shell reports again; it never guesses.

### 6.1 Modes

| Mode | Basis | स्कूल (स ् क ू ल), successive backspaces | Status |
|---|---|---|---|
| `grapheme` | UAX #29 extended grapheme cluster (latest, incl. conjunct rule) | ल → स्कू | **Default** where available |
| `code_point` | one code point | ल → ू → क → ् → स | override |
| `word` | UAX #29 word boundaries | whole word | override |
| `akshara` | syllable rule built from Unicode `Indic_Syllabic_Category` data; identical to `grapheme` for scripts already covered by the conjunct rule | — | override |
| `peel` | one code point, but never leaves a dangling virama / ZWJ / ZWNJ | ल → ू → क्→ स (i.e. स्कूल → स्कू → स्क → स → empty) | override, never default |
| `last_input` | undoes exactly what the last keystroke/chakra typed; after the cursor moves or the context changes, falls back to the configured default mode | — | override |

**Availability per script, decided by Unicode data.** For each layout the core checks, from its script's characters (`Indic_Syllabic_Category`), whether the script has a virama and, if so, whether the latest UAX #29 rules keep consonant + virama + consonant in one cluster. Nothing is hard-coded.
- Script without a virama (Latin, …), or with a virama that Unicode clusters (Devanagari and the other scripts covered by the conjunct rule): `grapheme` is available and is the default.
- Script with a virama that Unicode does **not** cluster (e.g. Kannada, Gurmukhi today): `grapheme` is **not available**; the default is `akshara`; a layout file declaring `grapheme`, or a settings file asking for `grapheme` on that layout, is **rejected** with a message; `backspace_modes()` omits it, so front ends never show it. When Unicode extends the rule to such a script, it switches over by itself.

### 6.2 Repeat escalation
`backspace_repeat_escalation` (global, default off): while backspace is held (touch hold via `RequestTimer`, or physical `repeat = true`), after a threshold (default 10 repeats) each further repeat deletes a `word`. Works with every mode.

### 6.3 Choice on backspace (grapheme mode)
Applies only in `grapheme` mode and only when no text is selected (§6: `DeleteSelection` comes first). Timing uses event times and `RequestTimer`; the core has no clock.
- **Conjunct cluster:** a last grapheme cluster that contains two or more consonants joined by a virama (UAX #29 conjunct rule), unless it is a **standard conjunct** with or without following signs. Standard conjuncts are the conjunct texts typed by keys on the layout's **hand-written** screens (e.g. क्ष ज्ञ त्र श्र in Devanagari); keys of generated screens do not count. Inside a longer cluster, a standard conjunct is one unit (क्ष्म offers क्ष, क्ष्, never क or क्).
- **Single tap on a conjunct cluster:** nothing is deleted at once. If no further backspace tap comes within `backspace_quick_ms`, a `DeleteChoice` list opens: the text before the cursor with one more unit of the cluster removed each time, from the whole cluster gone to only its last unit gone (उष्ट्या → उ, उष, उष्, उष्ट, उष्ट्, उष्ट्य). A unit is a code point, except a standard conjunct (one unit) and the invisible characters ZWJ, ZWNJ, variation selectors (U+FE00–FE0F, U+180B–U+180F) and the combining grapheme joiner (U+034F), which never end an option (they join the unit before them). Picking an option emits `DeleteBefore` for the removed text; it counts as typed output, so an option ending in a virama starts the preview. Each option's spoken name is its text.
- **Leaving the list:** `Dismiss`, any `Context` change or another layout closes it and **changes nothing**. Another backspace tap while it is open deletes the whole cluster and closes it.
- **Quick series:** a backspace tap within `backspace_quick_ms` of the previous one makes every tap of the series delete one **code point** (with the same invisible-character joining), whatever the cluster; a deferred first tap is deleted together with the second. The series ends when the gap exceeds `backspace_quick_ms`.
- **Ordinary cluster** (not a conjunct cluster, including standard conjuncts and कि, धू, न): a single tap deletes the whole cluster at once, with no waiting.
- **Hold:** once key repeat starts, every repeat deletes a whole cluster (no list); repeat escalation (§6.2) still applies. A list never opens from a hold.

## 7. Touch behaviour

### 7.1 Taps and screens
- A tap types the key's text or performs its action.
- `opens`: `after_one` (**default**) returns after one key (nukta, shift, chillu); `stay` remains; `toggle` switches back and forth.
- An `after_one` screen is used up only by a key that **types text** (character keys, chakra outputs, space, enter). Backspace and other actions (`hide`, `next_layout`, `next_input_method`) leave it open, so correcting a typo does not lose shift or nukta.
- In chakra mode the space key always types a space (touch has no confirm step).

### 7.2 Chakra mode (swipe off)

**Placement** (decided by the core from shell geometry):
- Normally the chakra is centred on the **touch-down point** (`placement = AtTouch`). *(Revisit at UI stage.)*
- If a chakra of `chakra_radius_px` centred there would extend beyond `keyboard_rect`, it is placed at `optical_center` (`placement = Moved`). All moved chakras therefore appear in one place.

**Selection, one rule for all keys:**
1. Direction is measured from the **touch-down point**. Within `dead_zone × radius` of it, nothing is highlighted; beyond, the element at that angle (from `SetWheel`) is highlighted.
2. **Exception:** while the finger is *inside the drawn chakra* (relevant only for moved chakras), the segment under the finger wins. Entering/leaving uses hysteresis: enter when distance to the chakra centre < r × (1 − h), leave when > r × (1 + h). Inside the moved chakra's own dead zone, nothing is highlighted. **Movement gate:** nothing is highlighted, by either rule, until the finger has moved more than `dead_zone × radius` from its touch-down point. This matters when the moved chakra is drawn under the finger: the touch-down point alone never selects a segment.
   **Shared empty slices** (keys listed in `SetWheel.share_empty`): every non-empty element keeps its own slice, and the angle of empty elements is given to the neighbouring non-empty elements so that they end with **equal widths** where that is possible (や ゆ よ on a 5-slice wheel: each 120°, each containing the slice of か く こ); otherwise each empty slice is split equally between its two neighbours. Nothing is dead on such a wheel.
3. For `AtTouch` chakras, rules 1 and 2 coincide, so ordinary keys behave exactly as the default mechanism.
4. Release commits the highlighted element's output by its array `mode` (`append`: key text + element text, e.g. क + ि = कि; `replace`: the element text alone, e.g. आ), or the key's own text if nothing is highlighted. An **empty element** commits nothing. `TouchCancel` commits nothing.

### 7.3 Swipe mode (swipe on)
- Taps type single characters.
- A path crossing ≥ 2 swipeable keys is a swipe; on release it is decoded (§9.3).
- Success: commit the top word followed by a space; alternatives go to suggestions.
- Failure (no candidates, e.g. empty lexicon): commit nothing, emit `Feedback(SwipeFailed)`. Documented behaviour.

## 8. Physical keyboard chakra

1. A consonant key (via `map` or from the OS layout) opens its chakra; the consonant is shown with `SetComposing`; the cursor starts at the centre (bare consonant).
2. **↑ / ←** step anticlockwise; **↓ / →** step clockwise. From the centre, clockwise goes to element 0, anticlockwise to the last element. The order wraps and never returns to the centre. A run of consecutive empty elements is one stop (shown as one blank); confirming there types nothing.
3. **Ctrl + arrow** jumps to the element nearest N / W / S / E by `SetWheel` angles (ties: clockwise; `SetWheel.compass` may override).
4. **Two arrows together** select a diagonal: on the first arrow the core waits `chord_window_ms` (`RequestTimer`); a second arrow in time makes a diagonal, otherwise it is a single step.
5. **Numpad 1–9 (except 5)** select their direction directly (by `SetWheel` angles).
6. **Confirm:** Numpad 5, Enter, Space, or the next consonant. Confirming commits the selection, or the bare consonant if nothing is selected. Space and Enter only confirm and insert nothing. The next consonant then opens its own chakra.
7. **Esc** closes the chakra and commits the bare consonant, even if a matra was highlighted.
8. **Backspace** with a chakra open cancels it, consonant included.
9. While a chakra is open, **Ctrl+arrow and Alt+arrow belong to the chakra** and never reach the app. Any other unrecognized key (Ctrl+C, Tab, …) confirms the current state and is then passed through.
10. With no chakra open, unhandled keys are passed through untouched.
11. **Compose sequences.** A layout's optional `[compose]` table maps key sequences to output (`` "`e" = "è" ``). A sequence's first key is held as composing text; a complete sequence commits its output; an impossible continuation commits the keys typed so far as they are. Works on physical keyboards and touch alike.

## 9. Lexicon, suggestions, swipe decoding, learning

### 9.1 Word sources
Format is declared explicitly (`format`); extension-based detection is only a fallback. Every reader yields `(entry, frequency)`. Text is NFC-normalized; entries containing characters the layout cannot type are dropped. Roles: `words` (default), `suffixes`, `ngrams`, `affixes`. A `suffixes` source becomes an attached ending class named `suffixes` that applies to every word (no strip or add), so older suffix lists keep working (§9.1a). An `affixes` source is a Hunspell `.aff` file, the one named in `[inflection] affixes`; the shell reads it and passes it with this role (the format value is ignored). Formats without counts: `plain` ranks by line order (first of n lines gets n, last gets 1); `hunspell` and `wordnet` give 1 per occurrence. A `freq` file may start with a header line. An entry in several sources gets the sum of their frequencies; past the entry limit the least frequent are dropped. Gzip is detected by its signature. A source with a malformed line is rejected whole (first bad line reported).

| Format | `format` | Phase |
|---|---|---|
| Plain list, one entry per line | `plain` | v1 |
| Entry + frequency (TSV, CSV, space-separated) | `freq` | v1 |
| Hunspell `.dic` (stems) | `hunspell` | v1 |
| Hunspell with `.aff` affix rules | `hunspell` + `[inflection] affixes` (§9.1a) | I1 |
| AOSP/LatinIME combined text (`word=…,f=…`) | `aosp` | v1 |
| Princeton-style WordNet files (`index.*`/`data.*`); lemmas, multi-word entries split | `wordnet` | v1 |
| Raw UTF-8 corpus, tokenized and counted | `corpus` | v1 |
| N-grams: `w1 w2<TAB>count` | `ngram` | v1 |
| Gzip-compressed variant of any format | automatic | v1 |
| Global WordNet LMF XML (Open Multilingual Wordnet) | `wn-lmf` | v2 |
| ARPA language-model file | `arpa` | v2 |
| IndoWordNet / Marathi WordNet native format | `indowordnet` | after the licence of the actual files is checked; no IndoWordNet data is bundled before that |

Note: WordNets list base forms without frequencies; for inflected languages, suffix data, corpora and learned usage compensate.

### 9.1a Inflection (stems and ending classes)
One language-agnostic model: a word is a **stem** plus an **ending** from an **ending class**. The linguistic knowledge lives in data, never in code.
- A layout declares classes in `[inflection]`: `affixes = "<Hunspell .aff file>"` (strip / add / condition rules, prefixes and suffixes, as in LibreOffice dictionaries) and/or hand-written `[[inflection.class]]` tables: `name`, optional `strip` (letters removed from the stem), optional `add` (letters added before the ending), optional `condition` (the stem must end with one of these), and either `endings = [ … ]` (the full endings allowed) or `starts = [ … ]` (open endings that must begin with one of these, as Japanese okurigana: 送 + らなかった). Optional `applies_to_all = true` (default `false`) makes the class apply to every word of the layout whose stem meets its `condition`, without a dictionary entry naming it (used where no word list carries classes, e.g. the Marathi set).
- `attached = true | false` per class (default `true`): attached endings join the word (Marathi घराला); separate ones are words of their own (Hindi postpositions are modelled as next-word predictions, not classes).
- Dictionary entries name their classes by Hunspell flags in a `.dic` file (read with the `FLAG` mode of the `.aff` file: one character, `long` or `num`), by SKK's okurigana letter (`table` conversion sources in SKK format: `おくr /送/贈/`, recognised by their form; candidate order gives descending frequencies), or by a third column in `freq` files (`word<TAB>freq<TAB>class,class`). Conversion sources may be declared with `format = "skk"`; the core recognises either form by its content.
- **Uses:** recognising a typed word as stem + ending (a known word even if only the stem is listed); completing to inflected forms with the right stem changes; learning stems, so using one form strengthens all; conversion: the reading is split into stem + ending, the ending must fit the entry's class, and the candidate is the converted stem plus the ending as typed (おくらなかった → 送らなかった).
- Hunspell expansion (formerly the v2 `expand = true`) is delivered by this model.

### 9.2 Suggestions (opt-in)
Driven by the text before the cursor:
- **Previous character is part of a word:** completions of the current prefix, including inflected forms (§9.1a); if the current word is a known word, also **endings** of its ending classes (shown as attachments, e.g. +ला, +ात; ranked by frequency and learned usage). Picking a completion replaces the partial word (`DeleteBefore` + `Commit`); picking an ending attaches it, applying the class's `strip`/`add` (मुलगा + ला → मुलग्याला).
- **Previous character is a space:** next-word predictions from n-grams (supplied and/or learned).
- Merged and ranked (at most 16; the shell shows as many as fit its width): completions and suffix attachments alternate by rank (each list in its own frequency order), duplicates once; next-word predictions use the longest matching n-gram context first, then shorter ones. Nothing in password fields. **Provisional space:** every pick is followed by a space that the core remembers as provisional. While it is the last thing typed: the suggestion bar shows the endings of the word just picked (if it has attached ending classes); picking an ending removes the provisional space, attaches the ending and adds a new provisional space; typing output that begins with a combining mark (General Category M, e.g. ा) also removes it first; punctuation that attaches to the previous word (Unicode line-break classes CL, CP, EX, IS, QU-closing, e.g. . , ? ! ) also removes it first; anything else keeps it. Backspace right after a pick removes only the provisional space. This serves attached endings (Marathi घराला, दुकानातून) and separate words (Hindi घर में: में is a next-word prediction) alike, without a language switch.
- No long-lived composing text (fragile in many Linux apps).

### 9.3 Swipe decoding
Template matching: resample the path; prefilter candidates by start/end key proximity; score shape and location distance against each candidate's ideal path through key centres (from `SetGeometry`); combine with frequency. Candidates and time are capped. Empty lexicon → no result.

### 9.4 Learning store (opt-in, encrypted)
- Tables: words (count, last-used day); suffix usage (when a committed word = known word + known suffix); bigrams.
- Learns only when `learning` is on; never in incognito, password fields, or fields with `no_learning`.
- Encryption: XChaCha20-Poly1305, 32-byte key from the shell, fresh random nonce per save; key zeroized after use.
- Blob: `magic "SCUD" | version u16 | nonce 24B | ciphertext`. Failed decryption is rejected with an error, never half-loaded.
- The core never fetches, derives or stores the key: Android Keystore, Secret Service or a user passphrase are the shell's job. The engine keeps the key it was given (wiped on drop) to encrypt later saves; an empty blob starts an empty store.
- Learning: when a commit ends a word, the word is counted with the current day (event `SetDay { day }`, days since 1970-01-01 in local time, sent by the shell); the previous word forms a bigram; a word that is a known word plus a known suffix records the suffix use (longest stem). Learned completions and bigrams come before dictionary ones; suffixes are ranked by learned use, then frequency. Emoji recents live in the store.
- Saving: `SaveUserData` after 20 learned changes, when the keyboard hides or switches input method with changes pending, and after `wipe_user_data()`. Export TSV lines: `word<TAB>w<TAB>count<TAB>day`, `suffix<TAB>stem<TAB>suffix<TAB>count<TAB>day`, `bigram<TAB>w1<TAB>w2<TAB>count<TAB>day`, `recent<TAB>emoji`. Pruning score: count × 30 / (30 + days since last use).

## 10. Internationalisation

- Catalog format: **Project Fluent** (`.ftl`), via the `fluent-bundle` crate (Apache-2.0/MIT); handles plurals and other locale rules.
- English catalog `i18n/en/core.ftl` is the source; translations live in `i18n/<locale>/`. Recommended translation platform: Weblate (free software).
- The English catalog is **compiled into the library**, so messages always have a final fallback even if the shell loads nothing. A shell may load a newer English catalog, which replaces the built-in one.
- The core produces **no user-facing literal strings**. Every validation error/warning, FFI error and default label is a **message ID with arguments**; `message(id, args)` renders it using the `ui_locales` fallback chain, ending in English.
- The same catalogs hold the shells' UI strings (settings screens, default labels for `enter`, `space`, `backspace`, …, and any future terminal tool), so there is one translation project for everything.
- Catalog bytes are passed in by the shell (`load_translations`), consistent with the no-I/O rule.
- Layout names: `name` (native) plus optional `display_names` per locale.

## 11. Limits and performance targets

| Input | Default limit |
|---|---|
| Layout file | 1 MiB |
| Settings file | 64 KiB |
| Translation catalog | 1 MiB per locale |
| One word source | 64 MiB |
| Merged lexicon | 500k entries |
| Learning store | 50k words, 5k suffix records, 100k bigrams (pruned by score) |
| `before_cursor` | 256 chars |

Targets (reference device: old 32-bit ARM phone, Replicant class): `handle_event` p99 < 1 ms; swipe decode < 50 ms with 100k words; compiled-lexicon load < 100 ms; memory < 20 MB with 100k words.

## 12. C ABI

- Opaque engine pointer; events in and actions out as plain `#[repr(C)]` structs; state, layout, warnings, errors, backspace modes and completions out as UTF-8 JSON; strings as UTF-8 pointer + length, owned by the engine, valid until the next call; byte buffers handed over as `ScBuffer` and released with `sc_free_buffer`. The header `ffi/include/swarachakra.h` is written by hand and compiled against the library in CI.
- `sc_engine_new` always returns a handle when given a valid output pointer; if creation failed, the handle holds only the errors (read with `sc_last_error`) and must still be freed. After a caught panic the handle loses its engine.
- Every function returns a status code and is wrapped in `catch_unwind`. Errors carry a message ID, arguments and the rendered text.
- Not thread-safe: one engine per keyboard instance, called from one thread. A shell may build a second engine on another thread (e.g. with dictionaries) and then hand it over to replace the first; each engine is still used by only one thread at a time.
- Functions: `sc_engine_new`, `sc_engine_free`, `sc_handle_event`, `sc_state`, `sc_layout`, `sc_layout_info`, `sc_add_word_source`, `sc_compile_lexicon`, `sc_load_compiled_lexicon`, `sc_load_user_data`, `sc_export_user_data`, `sc_wipe_user_data`, `sc_load_translations`, `sc_message`, `sc_unicode_version`, `sc_free_buffer`, `sc_last_error`; and, to cover all of §5: `sc_warnings`, `sc_backspace_modes`, `sc_lexicon_complete`, `sc_add_speech_source`, `sc_spoken_name`, `sc_spoken_key_name`; `sc_add_conversion_source`, and `sc_check_pack` (§3.1g; files as parallel lists of paths and contents, trusted keys as 32-byte public keys one after another; the accepted pack, or the errors, as JSON), and `sc_toml_to_json`, which reads a shell's own configuration file (same checks as other files: 1 MiB, UTF-8, TOML, `format_version = 1`) and returns it as JSON, for shells without a TOML reader. Until their milestones, the user-data calls accept their input and return empty results.
- Android and iOS builds must include 32-bit ARM targets (Replicant devices); minimum Android API is the lowest the Rust toolchain supports (to be verified, target API 21–23).

## 13. Acceptance tests

**Layout and settings**
1. Marathi, Latin and Urdu fixtures parse; each validator rejection rule has its own failing fixture; attribute precedence key > screen > defaults holds.
2. Missing or unknown `format_version` is rejected (layout and settings).
3. A layout without `[ipa]` behaves identically to the same layout with it; IPA for absent text yields a warning, not an error.

**Taps and screens**
4. Tapping a non-chakra key commits its text.
5. Nukta (`after_one`) then a key: commits it and returns to the main screen.

**Touch chakra**
6. Touch-down on क, move towards an element beyond the dead zone, release → क + that element's text (append array); release within the dead zone → `क`.
7. Touch-cancel during a chakra commits nothing.
8. Edge key whose chakra would leave `keyboard_rect`: `state()` reports `Moved` at `optical_center`; a northward move from the touch-down point selects north; moving onto the moved chakra's SE segment selects SE; jitter across the boundary within the hysteresis band does not flip modes. If the moved chakra covers the touch-down point, nothing is highlighted until the finger moves beyond the dead zone from that point; releasing before that types the key's own text.
9. For an `AtTouch` chakra, the same touch sequence yields the same selection whether evaluated by rule 1 or rule 2 of §7.2.

**Physical keyboard**
10. KeyK (→ क), →, Numpad 5 → `क` + element 0.
11. Ctrl+↓ selects S; Esc commits `क` only.
12. ↑ then → within 50 ms → NE. ↑ then → 80 ms apart → last element, then element 0.
13. With a chakra open, Ctrl+← and Alt+← are consumed; with none open, they give `PassThrough`.
14. A second consonant confirms the first chakra and opens its own.
15. Ctrl+C with a chakra open confirms, then passes through.
16. Numpad 5, Enter or Space with nothing selected → `क`; Space and Enter insert nothing.

**Swipe**
17. Swipe with an empty lexicon: no commit, `Feedback(SwipeFailed)`.
18. A path traced from known coordinates over a 5-word lexicon gives the expected top word.
19. A decoded swipe word and a picked suggestion are always committed with a following space; `auto_space` in settings is rejected as an unknown field.

**Lexicon and suggestions**
20. Every v1 reader loads its fixture and yields the expected pairs; untypable entries are dropped; gzip variants load identically.
21. Compiled lexicon round-trips with identical search results.
22. Suggestions on: prefix "कर" returns completions ranked by frequency; off: none.
23. Current word `घर` known with an attached ending class: endings appear ranked; picking +ला gives घराला; for मुलगा (class with `strip = "ा"`, `add = "्या"`) picking +ला gives मुलग्याला.
24. After a space, with n-grams loaded, next-word predictions appear.

**Learning**
25. Learning on: committed words stored; off, incognito, password field or `no_learning`: nothing stored.
26. Blob round-trips with the right key; fails cleanly with a wrong key or one flipped byte.
27. Wipe leaves an empty store.
28. Suffix usage and bigrams are recorded when learning is on.

**Text and backspace**
29. On स्कूल: `grapheme` → ल, then स्कू; `code_point` → ल, ू, क, ्, स; `peel` → स्कू, स्क, स, empty; `word` deletes the whole word; `akshara` equals `grapheme` for Devanagari and groups syllables correctly in a fixture script outside the conjunct-rule set (chosen from Unicode data); `last_input` after a chakra typed कि deletes कि, and after a `Context` change falls back to the default mode.
30. Repeat escalation on: after the threshold, repeats delete words (touch hold and physical repeat); off: no escalation; works with every mode.
31. Input in other normalization forms is committed as NFC.

**Internationalisation**
32. Every message the core can emit has an ID in the English catalog (checked by a test that enumerates IDs); a missing translation falls back along `ui_locales` to English; a pseudo-locale catalog renders every ID.

**Arrays (milestone 5b)**
36. Arrays with 2, 10 and 12 elements parse; 1 or 13 elements, or an array with every element empty, are rejected; old fields `ring`, `chakra`, `directions`, `start_angle` are rejected as unknown; the shorthand list equals `{ elements = [ … ] }`.
37. `SetWheel { start_angle = -18 }` with a 10-element array: a swipe straight right selects element 3, straight left element 8; without `SetWheel`, start_angle is 0; a tap types the key's own text.
37a. A per-key `SetWheel` override of 90° on a 2-element array splits the circle into right and left halves. `PickElement` on a key commits that element by its mode, with no wheel.
38. Swiping into an empty element and releasing commits nothing; every other element keeps its direction (removing क् from the क array leaves का … कौ exactly where they were).
39. `state()` reports consecutive empty elements as one merged empty range.
40. Mode: an `append` template on क gives `कि`; the inline `replace` array on अ gives `आ`; a key's `mode` overrides its template's; with no mode set, `replace` applies.
41. Inline arrays and templates behave identically for the same contents.
42. Layouts containing `width`, `shade`, `row` or `@gap` are rejected (unknown field / undefined key); a screen's `keys` order changes nothing; duplicate key IDs on one screen are rejected.

**Key IDs, screens, preview, long-press, layouts (milestone 5c)**
43. Key IDs: a literal key's ID is its text, a `[key.id]` key's is `id`; `opens` without `return` behaves as `after_one`.
44. Group expressions: `$consonants - $ra` excludes र; unknown names are rejected.
45. A generated trakar screen has क्र (ID क्र) with source क on `main`, with the same array; र stays (`keep`) or is absent (`drop`); with `drop`, backspace, space and screen keys are kept. A `map` screen (Malayalam chillus) has ൻ (ID ൻ) with source ന and leaves unmapped letters out; a `map` entry for a key not on the base screen is rejected; `add = ["@़"]` puts the bare nukta on the nukta screen, and adding an ID already there is rejected; a screen both written and generated is rejected.
46. Redundant preview triggers (`्` with `र्`) are rejected. Preview: after क् the state reports prefix क् on the consonant group; after ष् it becomes क्ष्; typing ा, an action key, or a `Context` change ends it; outputs are unchanged by the mode.
47. Long-press: a `layouts` action emits only `ShowLayouts` after `long_press_ms` (no `NextInputMethod`, no switch); `next_input_method` fires after `long_press_ms`; `lock` keeps the shift (or nukta) screen until the key is pressed again; `keys` opens a one-key page; no long-press while an array is open; a `lock` key missing from its own screen is rejected.
48. Master file: `next_layout` follows settings `layout_order` limited to `enabled`, `previous_layout` goes the other way, both wrapping around; missing ids follow in master order; duplicate ids are rejected; `state()` reports the active layout.
49. Backspace availability: a Devanagari layout offers `grapheme` (default); a Kannada fixture does not, defaults to `akshara`, and settings asking for `grapheme` on it are rejected; a Latin layout offers `grapheme`.

**Unicode-driven features (milestone 5e; 55 in milestone 7)**
50. A generated shift screen with `transform = "uppercase"` turns a → A and ß → SS in place; digits and punctuation are kept.
51. *(Removed in 5e: the script check was dropped, see `docs/decisions.md`.)*
52. With `languages = ["mr"]`, a layout missing ळ warns; with every exemplar covered, no warning; without `languages`, no check.
53. Labels starting with a combining mark (ि, ं, ्) are flagged in `layout()` and `state()`; base letters are not.
54. Typing conjoining jamo ᄒ, ᅡ, ᆫ commits text that normalizes to 한; backspace by `grapheme` removes the whole syllable.
55. (Milestone 7) Word boundaries for Thai, Lao, Khmer and Burmese text come from the ICU4X segmenter: `word` backspace, lexicon tokenizing and learning split such text into words although it has no spaces.

**Speech, conversion, emoji, compose**
57. Spoken names: by default the output itself (क; कि for its ि element); a `[speech.mr]` entry overrides; a lone mark or ZWJ falls back to the CLDR annotation, then the Unicode name; actions use message IDs.
58. Conversion with the `table` engine: typed keys build the reading as composing text; candidates appear ranked; picking commits; backspace edits the reading; an unknown engine is rejected.
59. Emoji: enabled by master or setting, the emoji key opens the screen; categories and variants come from the data; search routes keys to the query, not the app; recents are stored only with learning on; disabled → emoji keys hidden.
60. Compose: `` ` `` then `e` commits è; `` ` `` then `q` (no sequence) commits `` `q ``.
61. With `has_selection = true`, backspace in any mode emits only `DeleteSelection`; the next repeat (selection gone, new `Context`) deletes by the active mode.
62. Grapheme mode, one tap on उष्ट्या: nothing deleted; after `backspace_quick_ms` a `DeleteChoice` list उ, उष, उष्, उष्ट, उष्ट्, उष्ट्य opens; picking उष् deletes `्ट्या` and starts the preview; `Dismiss` or a `Context` change leaves the text unchanged; another backspace while open deletes ष्ट्या.
63. Standard conjuncts: one tap on क्ष or क्षा (Devanagari layout has a क्ष key) deletes it at once; on क्ष्म the list is क्ष, क्ष् ; a trakar form क्रि is not standard.
64. Quick series on उष्ट्यामधून: taps within the window delete न, ू, ध, then ा, य, ् … one code point each; र्‍य never stops after the ZWJ.
65. Hold on उष्ट्यामधून: repeats delete न, धू, ष्ट्या (whole clusters), never a list.
66. With text selected, one tap emits only `DeleteSelection` and no list; in `peel`, `code_point`, `akshara` and `word` modes no list ever opens.
67. Shared empty slices: `[ゃ, "", ゅ, "", ょ]` with `share_empty` gives each element 120°, each containing its own 72° slice; without it the empty slices are dead.
68. `elements = true, compose = true, suffix = "\u3099"` on a kana main screen: か's array becomes が ぎ ぐ げ ご; は's ば … ぼ; な, ま, ら are dropped; あ keeps an empty own text with only ゔ; the same with U+309A keeps only は (ぱ … ぽ).
69. A generated screen based on a generated screen (拗音 → 拗音+濁点) gives ぎ + ゃ = ぎゃ; a cycle of bases is rejected; `map = { "拗音" = "@拗音濁" }` replaces a function key in place.
70. Composing with the text before the cursor: after 가, committing ᆨ leaves 각 in the app (DeleteBefore 가, Commit 각); after か, U+3099 leaves が; outputs that do not compose are committed as they are.
71. Inflection: with a class `oblique-aa` (`strip = "ा"`, `add = "्या"`, endings ला ने …) on मुलगा, typing मुलग्याला is recognised as a known word; completions of मुल include मुलग्याला; learning मुलग्याला raises मुलगा and its other forms.
72. Hunspell rules from a `.aff` file produce the same forms as the matching hand-written class; a `starts` class accepts any ending beginning with a listed character.
73. Conversion with an SKK source: おくらなかった offers 送らなかった; おくる offers 送る; an ending not allowed by the entry's class offers nothing for that split.
74. Provisional space: after picking घर, picking +ला gives `घराला ` (one space); typing ा after a pick removes the space; typing `.` removes it; typing क keeps it; backspace right after a pick removes only the space.
75. Layout short name: `short_name` defaults to the first akshara of `name` (हिन्दी → हि, मराठी → म, മലയാളം → മ); an explicit `short_name` wins (`En`); one longer than 3 grapheme clusters is rejected. `layout_info()` lists every loaded layout's header, including word and conversion sources.
76. Emoji data added after the emoji screen opened: before it, `state().emoji.loaded` is false with no categories; after `add_emoji_list`, the categories appear without reopening.
77. Layout arrows: with two or more layouts enabled, `previous_layout` and `next_layout` keys are in `state()` and switch backward and forward; with one layout enabled they are absent from `state()`.
78. Pack check: `check_pack` accepts a pack whose `pack.toml` is signed by a trusted key and whose files match their hashes, and reports its id, version and layouts; it rejects a bad signature, an unknown key, a hash mismatch, a missing or extra file, a `format` newer than the core's, and a layout that fails validation, each with its own error.
79. Installed layouts: an engine created from the bytes of installed layouts, without a master `layouts` list, orders them by `layout_order`, then by master order for named ones, then by id; a pack-installed layout behaves exactly as the same layout bundled.
80. Emoji search in several languages: with English and Marathi names loaded, `smile` and `स्मित` both return 😊 (or whichever emoji the CLDR data gives both names); with only English loaded, `स्मित` returns nothing.
81. `emoji_all()` lists every category in Unicode order with all its emojis and variants (no `Component` group); `state().emoji` carries no category emojis.
80. Lattice conversion (J1): with a small dictionary, a typed phrase converts into segments (きょうは / いい / てんきです → 今日はいい天気です); space cycles the focused segment's candidates; focus and resize events re-cut the segments; backspace returns to the reading; a picked non-first candidate is learned and wins next time (not with learning off); with the bundled NAIST-jdic data, きょうはいいてんきです converts to 今日はいい天気です or 今日は良い天気です (NAIST-jdic has no common hiragana いい).

**Robustness**
33. Inputs over every size limit are rejected without a panic; FFI functions return errors instead of unwinding.
34. Fuzz targets (layout parser, settings parser, every format reader, catalog loader, user-data loader, event stream) run without panics.
35. The same event log always produces the same actions.

## 14. Milestones for Claude Code

One milestone per session; done only when its tests pass. **Order:** the core the Android shell needs and the C ABI first, then the Android shell, then the remaining core features (each with its Android part), then desktop (physical keyboard, Linux) and other platforms. `docs/milestones.md` holds the authoritative order.

| # | Milestone | Tests |
|---|---|---|
| 1 | Workspace, toolchain pin, cargo-deny, layout + settings parsing and validation | 1–3 |
| 2 | i18n catalog and message IDs (used by everything after) | 32 |
| 3 | Text utilities and backspace modes (except `last_input`) | 29 (partly), 31 |
| 4 | Engine: taps, screens, `state()`, `layout()`, repeat escalation | 4–5, 30 |
| 5 | Touch chakra incl. moved chakras; `last_input` | 6–9, 29 (rest) |
| 5b | Flexible rings (now arrays): 2–12 elements, empty elements, append/replace, inline; visual fields removed | 36–42 |
| 5c | Groups, generated screens, preview, long-press, master file and layout order, per-script backspace availability | 43–49 |
| 5d | First real layouts, designed fresh; gap report | layouts validate |
| 5e | Case transform, script and coverage checks, combining-mark flags, spoken names, Hangul via NFC | 50–54, 57 |
| 7 | Lexicon, v1 readers, compiled cache; word segmentation for scripts without spaces | 20–21, 55 |
| 8 | Suggestions (completions, suffixes, next word) | 22–24 |
| 8b | Conversion interface and `table` engine | 58 |
| 8c | Emoji screen with search | 59 |
| 9 | Learning store and encryption | 25–28 |
| 10 | Swipe capture and decoding | 17–19 |
| 11 | C ABI, header, panic safety | 33 |
| 12 | Fuzzing, determinism, benchmarks | 34–35 |
| A1 | Android shell emulating `niruvt/swarachakra` | on device |
| 6 | Physical keyboard chakra, chords, timers; compose sequences (desktop stage) | 10–16, 60 |

## 15. Verified facts (December 2026) and notes

- Unicode 15.1 changed UAX #29 grapheme clustering to aksara (conjunct) behaviour for six scripts, Devanagari among them (स्कूल = 2 clusters). The exact script set comes from the Unicode data files (`Indic_Conjunct_Break`).
- KWin implements input-method **v1** and does not implement virtual-keyboard v1; wlroots compositors and Phoc implement input-method v2; Mutter implements neither (GNOME via IBus). Relevant to shells only.
- IndoWordNet licence is unclear (an LDC user agreement exists for the Hindi WordNet). No IndoWordNet data is bundled until the licence of the actual files is checked.
- Marathi array contents are taken from the original Swarachakra source; check its licence before reusing any assets.

## 16. Open items

- **Long-press:** whether keys have it, and what it does. Decided later.
