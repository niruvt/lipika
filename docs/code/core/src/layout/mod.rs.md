# core/src/layout/mod.rs

The layout model: the types a parsed layout file turns into (spec §3). The parsing itself lives in `parse.rs`. After parsing, every key is *resolved*: its final attributes and its array are worked out once, so later code never repeats the key > row > defaults lookup. A layout holds no visual information; sizes, colours and shapes belong to the shells.

## Module and constants (L1–L20)
`mod parse` pulls in the parser file, and `pub use` re-exports its `parse_layout`. The message IDs are imported for the default key labels. The constants are the supported format version (also named `LAYOUT_FORMAT`, the newest layout format a language pack may declare, spec §3.1g), the allowed array lengths (2–12 elements), the default for `swipeable`, and the name prefix of generated long-press pages (`long_press.<key id>`).

## Layout, Inflection, InflectionClass (L21–L45, L76–L92)
The whole layout: ID, native name, names per UI locale, short name, script code, text direction, whether swipe is allowed, its backspace default and the backspace modes its script offers (default first, spec §6.1), word sources, an optional conversion engine, the languages whose coverage is checked, its own spoken names per locale (`[speech.<locale>]`), groups, the optional preview, array templates, the two key arrangements, and the physical and IPA sections. There are no wheel angles: those are shell data (spec §3.1a). Collections use `BTreeMap`, a map kept sorted by key. Its iteration order is always the same, which helps keep the core deterministic (spec §1.2). `ipa` is simply empty when there is no `[ipa]` table, so a layout without IPA behaves identically by construction. `standard_conjuncts` lists the conjuncts typed by keys of hand-written screens (spec §6.3). `inflection` holds the `[inflection]` table: the affix file name and the hand-written ending classes (`Inflection`, `InflectionClass`: name, strip, add, condition, endings or starts, attached, applies to all).

## LayoutInfo and Layout::info (L47–L74)
The header of a layout as `layout_info()` reports it (spec §5.4): ID, name, display names, short name, word sources, conversion sources and the inflection affix file. `info` copies these out of a parsed layout.

## TextDirection, Conversion, WordSource, WordFormat, WordRole (L94–L197)
Small types for the header: left-to-right or right-to-left, a conversion declaration (spec §3.1e: the engine, `table` or, since J1, `lattice`, and its source files, each in the `table`, `skk`, `lattice_words` or `lattice_matrix` format; the core recognises the formats itself, so these names only describe the files), and a word list with its file, format and role (`words`, `suffixes` or `ngrams`). The format is one of the v1 readers of spec §9.1 (`plain`, `freq`, `hunspell`, `aosp`, `wordnet`, `corpus`, `ngram`); v2 formats are not accepted yet. Each enum has a `named` function that maps the spelling in the TOML file to the value. `pub(crate)` makes the function visible inside the core crate only, not to its users; the format and role names are public, because shells pass them to `add_word_source`. The word-source role `affixes` is a Hunspell `.aff` file, and a conversion source may also be declared as `skk`.

## Array and ArrayMode (L211–L221)
An array (spec §3.1a): an ordered list of 2–12 elements, the related outputs a key can give besides its own text, and its mode. An element may be empty: it types nothing but keeps the others at their positions. `mode` decides what an element types: `replace` gives the element alone, `append` the key's text followed by the element. How elements are reached is the shell's business: a wheel (the chakra) or a list.

## Screen and Screen::key (L233–L242)
A screen is a set of keys; their order means nothing, because placement belongs to the shell's geometry file (spec §3.1). `key` finds a key by its ID.

## Key (L244–L256)
A key carries its ID, its source and its resolved attributes: the content, the label, whether that label (or the key's text) starts with a combining mark, its array (or none), whether it takes part in swipe paths, what screen it opens, what action it performs, and what its long-press does. The ID is how shells, settings and tests name the key; it never decides placement. The source is set only on generated screens: the ID of the base key this key was made from, so the shell can draw it in that key's place (spec §3.1b). The combining flag tells every shell to draw the label on a dotted circle ◌ (spec §3.1d). The array is a full copy, whether it came from a shared template or was written on the key, with the key's own `mode` already applied.

## Key::text (L258–L268)
A key's own text: what a tap without a swipe types. For a literal key, that is the text. For a key table (`@id`), it is the label, so the अ key types अ. Keys that perform an action or open a screen have no text of their own.

## KeyContent (L270–L274)
What the screen entry was: literal text such as `"क"`, or a reference such as `@nukta` to a `[key.nukta]` table.

## LongPress and Preview (L276–L287)
A key's long-press (spec §3.1b) is an action to perform, a lock of the screen the key opens, or a one-key page, named by the screen it lives in. A layout's `Preview` (at most one) holds the triggers after which it starts and the key texts it applies to.

## Opens and ScreenReturn (L289–L300)
A screen switch: the target screen and when to come back: `after_one` (the default), `stay` or `toggle`.

## KeyAction (L313–L324)
The special actions a key can perform: backspace, enter, space, next layout, previous layout (A6), next input method, hide. A key without a `label` shows a default label, and `label_id` gives the message ID of that label for each action (`label-backspace`, `label-enter`, …), so the shell renders it in the user's language. `layouts` (A4b) asks for the shell's list of layouts; it is what every bundled space key does on a long press. `layouts` (A4b) asks for the shell's list of layouts; it is what every bundled space key does on a long press.

## Physical and PhysicalSource (L357–L367)
The physical keyboard section. Characters come either from the operating system's keyboard layout (`os`) or from `map`, which maps W3C key codes such as `KeyK` to text.
