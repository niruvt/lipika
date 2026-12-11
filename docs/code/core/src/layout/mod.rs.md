# core/src/layout/mod.rs

The layout model: the types a parsed layout file turns into (spec §3). The parsing itself lives in `parse.rs`. After parsing, every key is *resolved*: its final attributes are worked out once, so later code never repeats the key > row > defaults lookup.

## Module and constants (L1–L17)
`mod parse` pulls in the parser file, and `pub use` re-exports its `parse_layout`. The message IDs are imported for the default key labels. The constants are the supported format version, the row width above which the validator warns (12, chosen with the user), the defaults a key gets when no level sets a value (width 1.0, swipeable), and `COMPASS`: the eight physical directions, clockwise from north. A direction's position in that list is its index everywhere else.

## Layout (L19–L33)
The whole layout: ID, native name, names per UI locale, script code, text direction, whether swipe is allowed, word sources, chakra templates, the two key arrangements and the physical and IPA sections. Collections use `BTreeMap`, a map kept sorted by key. Its iteration order is always the same, which helps keep the core deterministic (spec §1.2). `swipe_screens` is an `Option` because a layout may not define a swipe arrangement. `ipa` is simply empty when there is no `[ipa]` table, which is how "without IPA behaves identically" holds by construction.

## TextDirection, WordSource, WordRole (L35–L74)
Small types for the header: left-to-right or right-to-left, and a word list with its file, format and role (`words`, `suffixes` or `ngrams`). Each enum has a `named` function that maps the spelling in the TOML file to the value. `pub(crate)` makes the function visible inside the core crate only, not to its users.

## ChakraTemplate (L76–L81)
A ring of 4, 8 or 12 outputs, clockwise from north, plus `physical`: for each of the eight compass directions, the ring slot that a physical keyboard direction selects. The parser fills in that slot for every direction, so the engine never has to work out angles itself.

## Screen, Row, Key, KeyContent (L83–L109)
A screen is rows, and a row is keys. A `Key` carries its resolved attributes. `chakra` is the template name, or nothing when the key has no chakra. `label`, `shade` and `width` are hints for the shell, passed through unread. The key also carries what it opens and what action it performs. `KeyContent` records what the row entry was: literal text such as `"क"`, or a reference such as `@nukta` to a `[key.nukta]` table.

## Opens and ScreenReturn (L111–L133)
A screen switch: the target screen and when to come back: `after_one`, `stay` or `toggle`. The parser only records the choice; what each mode does is the engine's job (milestone 4).

## KeyAction (L135–L168)
The special actions a key can perform: backspace, enter, space, next layout, next input method, hide. A key without a `label` shows a default label, and `label_id` gives the message ID of that label for each action (`label-backspace`, `label-enter`, …), so the shell renders it in the user's language.

## Physical and PhysicalSource (L170–L190)
The physical keyboard section. Characters come either from the operating system's keyboard layout (`os`) or from `map`, which maps W3C key codes such as `KeyK` to text.
