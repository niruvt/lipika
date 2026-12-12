# core/src/layout/mod.rs

The layout model: the types a parsed layout file turns into (spec §3). The parsing itself lives in `parse.rs`. After parsing, every key is *resolved*: its final attributes and its ring are worked out once, so later code never repeats the key > row > defaults lookup. A layout holds no visual information; sizes, colours and shapes belong to the shells.

## Module and constants (L1–L22)
`mod parse` pulls in the parser file, and `pub use` re-exports its `parse_layout`. The message IDs are imported for the default key labels. The constants are the supported format version, the allowed range of ring slot counts (2–12), the default for `swipeable`, the reserved key name `gap`, the name prefix of generated long-press pages (`long_press.<key id>`), and `COMPASS`: the eight physical directions, clockwise from north. A direction's position in that list is its index in a ring's physical table.

## Layout (L24–L44)
The whole layout: ID, native name, names per UI locale, script code, text direction, whether swipe is allowed, the layout's slot count and start angle for rings, its backspace default and the backspace modes its script offers (default first, spec §6.1), word sources, groups, the optional preview, ring templates, the two key arrangements, and the physical and IPA sections. Collections use `BTreeMap`, a map kept sorted by key. Its iteration order is always the same, which helps keep the core deterministic (spec §1.2). `directions` is an `Option` because a layout without rings needs no slot count. `ipa` is simply empty when there is no `[ipa]` table, so a layout without IPA behaves identically by construction.

## TextDirection, WordSource, WordRole (L46–L74)
Small types for the header: left-to-right or right-to-left, and a word list with its file, format and role (`words`, `suffixes` or `ngrams`). Each enum has a `named` function that maps the spelling in the TOML file to the value. `pub(crate)` makes the function visible inside the core crate only, not to its users.

## Ring and RingMode (L87–L100)
A ring (chakra) of 2–12 slots (spec §3.1a). Slot *i* points at `start_angle + i × 360 / directions` degrees, clockwise with 0° up, and each slot covers an equal slice around its angle. An entry may be empty: that slot types nothing but still holds its place, so the others keep their directions. `mode` decides what a slot types: `replace` gives the slot's text alone, `append` the key's text followed by the slot's text. `physical` gives, for each of the eight compass directions, the slot a physical keyboard direction selects.

## Screen, Row, Key (L112–L131)
A screen is rows, and a row is keys; rows may have any number of keys. A `Key` carries its resolved attributes: the label (content shown on the key), its ring (or none), whether it takes part in swipe paths, what screen it opens, what action it performs, and what its long-press does. The ring is a full copy, whether it came from a shared template or was written inline on the key, with the key's own `mode` already applied.

## Key::text (L133–L144)
A key's own text: what a tap without a swipe types. For a row entry written as text, that is the text. For a key table (`@id`), it is the label, so the अ key types अ. Keys that perform an action or open a screen, and gaps, have no text of their own.

## KeyContent (L146–L151)
What the row entry was: literal text such as `"क"`, a reference such as `@nukta` to a `[key.nukta]` table, or a gap (`"@gap"`), a position that holds space and does nothing.

## LongPress and Preview (L153–L164)
A key's long-press (spec §3.1b) is an action to perform, a lock of the screen the key opens, or a one-key page, named by the screen it lives in. A layout's `Preview` (at most one) holds the triggers after which it starts and the key texts it applies to.

## Opens and ScreenReturn (L166–L177)
A screen switch: the target screen and when to come back: `after_one`, `stay` or `toggle`.

## KeyAction (L190–L198)
The special actions a key can perform: backspace, enter, space, next layout, next input method, hide. A key without a `label` shows a default label, and `label_id` gives the message ID of that label for each action (`label-backspace`, `label-enter`, …), so the shell renders it in the user's language.

## Physical and PhysicalSource (L225–L235)
The physical keyboard section. Characters come either from the operating system's keyboard layout (`os`) or from `map`, which maps W3C key codes such as `KeyK` to text.
