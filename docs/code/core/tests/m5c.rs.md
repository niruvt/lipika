# core/tests/m5c.rs

The acceptance tests of milestone 5c (spec §13, tests 43–49): gaps, groups, generated screens, preview modes, long-press, the master file with layout order, and per-script backspace availability.

## Fixtures and inline documents (L1–L65)
The fixture layouts and master file, a one-layout master file (`ONE`) and a three-layout one (`THREE`, Marathi, Latin, Kannada), empty settings, and the same pixel geometry as the other engine tests. `TEST_LAYOUT` is a tiny Latin layout with a 2-slot ring on every key: a gap between `x` and `y`, a `y` key whose long-press would hide the keyboard (but which has a ring), and a `.` key without a ring whose long-press opens a page of ! and ?. `GENERATED` is a tiny Devanagari layout whose trakar screen is generated with `others = "blank"`.

## Helpers (L67–L190)
`layout_engine` builds an engine from a master file, layouts and settings and fails the test if it is rejected; `engine` does this for a single layout. `engine_errors` and `layout_errors` expect a rejection and return its message IDs; `parse` expects a layout to parse. `add_geometry` lays out a screen's keys as a grid of 100-pixel squares. `tap` presses and releases a key, `swipe` presses, moves 50 pixels at a given angle and releases, and `hold` presses, lets the timer reach 399 and then 400 ms, and releases. `commits` collects typed text, `context` reports new text before the cursor, and `prefix` reads the preview prefix from the state.

## Test 43: gaps (L191–L204)
A gap is in the model as a gap, not swipeable and without a ring. Touching it gives no actions at all, opens no chakra and presses nothing. A key table named `gap` is rejected.

## Test 44: group expressions (L206–L215)
The Marathi consonant group includes र, yet the generated trakar screen leaves र alone, because it uses `$consonants - $ra`; ख becomes ख्र. An unknown group name is rejected.

## Test 45: generated screens (L217–L235)
On Marathi trakar, क्र sits exactly where क is on `main`, with the same ring, and अ (not in the group) is kept; rafar gives र्क. With `blank`, र becomes a gap while its neighbours become क्र and ख्र. A screen with both rows and `generate` is rejected, and so is a `generate` without prefix or suffix.

## Test 46: preview mode (L237–L257)
Swiping क to halant types क् and starts the `conjunct` preview with prefix क् on the consonant group. ख् extends it to क्ख्. खा (not ending in halant) ends it. It also ends after an action key (space) and after a `Context` change. Throughout, the typed text is exactly what the keys type.

## Test 47: long-press (L259–L304)
Holding space asks for a timer at 400 ms; nothing happens at 399, the input-method switch happens at 400, and the release types no space. Holding nukta locks its screen: two nukta letters are typed and the screen stays, until the nukta key on that screen is pressed. Holding `.` opens its page `long_press.dot`, where one key is typed and the page closes. Holding `y`, whose ring is open, never fires its long-press; the release types `y`.

## Test 48: master file and layout order (L306–L333)
The fixture master file starts on Marathi. With `layout_order = ["en"]`, English comes first, and its `next_layout` key moves to Marathi, the next in master order. With `enabled` limited to Kannada and English, the same key moves to Kannada instead, and the unknown id `zz` in `layout_order` gives a warning. Enabling only unknown ids, using one layout id twice, or giving fewer layouts than the master file names are rejected.

## Test 49: backspace availability (L335–L351)
Marathi and Latin offer `grapheme` as their default; Kannada offers `akshara` as default and no `grapheme`, both from the engine and from the parsed layout. Settings asking for `grapheme` on Kannada are rejected, and so is a Kannada layout that declares it.
