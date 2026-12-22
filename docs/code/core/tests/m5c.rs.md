# core/tests/m5c.rs

The acceptance tests of milestone 5c (spec §13, tests 43–49), as revised by the 5d follow-up: key IDs, groups, generated screens, preview, long-press, the master file with layout order, and per-script backspace availability.

## Fixtures and inline documents (L1–L89)
The fixture layouts and master file, a one-layout master file (`ONE`) and a three-layout one (`THREE`, Marathi, Latin, Kannada), empty settings, and the same pixel geometry as the other engine tests. `TEST_LAYOUT` is a tiny Latin layout with a 2-element array on every key: `x`, a `y` key whose long-press would hide the keyboard (but which has an array), and a `.` key without an array whose long-press opens a page of ! and ?. `GENERATED` is a tiny Devanagari layout with a matra array, a backspace key and a `mark` key table (a bare nukta without an array), and three generated screens: trakar with `others = "drop"`, a `mapped` screen whose `map` gives क the text क़ and makes `mark` from ख, and which adds an `extra` key, and a `plain` rafar-like screen that sets `array = false` for the keys it changes.

## Helpers (L91–L224)
`layout_engine` builds an engine from a master file, layouts and settings and fails the test if it is rejected; `engine` does this for a single layout and sends `SetWheel` with −18°, the Marathi fixture's old angle, so the swipe directions below stay as they were. `engine_errors` and `layout_errors` expect a rejection and return its message IDs; `parse` expects a layout to parse, and `mr_text` gives the Marathi fixture as text, for tests that change one line of it. `add_geometry` lays out a screen's keys as a grid of 100-pixel squares, eleven per row in listed order. `tap` presses and releases a key, `swipe` presses, moves 50 pixels at a given angle and releases, and `hold` presses, lets the timer reach 399 and then 400 ms, and releases. `commits` collects typed text, `context` reports new text before the cursor, and `prefix` reads the preview prefix from the state.

## Test 43: key IDs and the default return (L226–L238)
A literal key's ID is its text (क); a key table's ID is its name (`nukta`), and its content records that name. Nukta's `opens` has no `return`, so it means `after_one`.

## Test 44: group expressions (L240–L249)
The Marathi consonant group includes र, yet the generated trakar screen keeps र unchanged, because it uses `$consonants - $ra`, while ख becomes ख्र. An unknown group name is rejected.

## Test 45: generated keys and their source (L251–L293)
On Marathi trakar, क्र has its own ID and records क as its source, with the same array as क on `main`; there is no key with ID क on that screen. अ (not in the group) is copied with its source `a`; rafar's र्क records क. Keys on written screens have no source. With `drop`, र is absent while क्र and ख्र are there, and the backspace key stays, recording its own source. On the mapped screen, क़ records क and keeps its array, `mark` records ख and has no array, unmapped र is left out, and the added `extra` key has no source. The plain screen's `array = false` removes the array from र्क. Adding a key whose ID is already on the screen, a `map` entry naming a key the base screen lacks, a screen both written and generated, and a generated screen with no change are all rejected.

## Test 46: preview (L295–L322)
In the Marathi fixture, adding र् as a second trigger next to ् is rejected as redundant, and so is the same trigger twice. Swiping क to halant types क् and starts the preview with prefix क् on the consonant group. ख् extends it to क्ख्. खा (not ending in halant) ends it. It also ends after an action key (space) and after a `Context` change. Throughout, the typed text is exactly what the keys type.

## Test 47: long-press (L324–L382)
Holding space asks for a timer at 400 ms; nothing happens at 399; at 400 only `ShowLayouts` is emitted (no input-method switch, no layout switch, A4b), and the release types no space. Holding enter, whose long press is `next_input_method`, still fires `NextInputMethod`. Holding nukta locks its screen: two nukta letters are typed and the screen stays, until the nukta key on that screen is pressed. Removing the nukta key from the nukta screen is rejected, because its lock could never be released. Holding `.` opens its page `long_press.dot`, where one key is typed and the page closes. Holding `y`, whose array is open, never fires its long-press; the release types `y`.

## Test 48: master file and layout order (L384–L412)
The fixture master file starts on Marathi. With `layout_order = ["en"]`, English comes first, and its `next_layout` key moves to Marathi, the next in master order. With `enabled` limited to Kannada and English, the same key moves to Kannada instead, and the unknown id `zz` in `layout_order` gives a warning. Enabling only unknown ids or using one layout id twice is rejected. Since P1, giving fewer layouts than the master file names is fine: the master only orders the layouts that are installed, so an engine with Marathi alone starts on Marathi.

## Test 49: backspace availability (L414–L433)
Marathi and Latin offer `grapheme` as their default; Kannada offers `akshara` as default and no `grapheme`, both from the engine and from the parsed layout. Settings asking for `grapheme` on Kannada are rejected, and so is a Kannada layout that declares it.
