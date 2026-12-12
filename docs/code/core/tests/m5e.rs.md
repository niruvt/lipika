# core/tests/m5e.rs

Acceptance tests 50–54 and 57 of milestone 5e (spec §3.1d, §12): case transforms, the script and coverage warnings, combining-mark flags, Hangul, and spoken names.

## Imports and constants (L1–L82)
The Marathi fixture, a one-layout master file, empty settings, settings whose UI locale is Marathi, and a keyboard rectangle. Four small layouts follow. `CASED` is a Latin layout with `a`, `ß`, `ǆ`, a digit, a punctuation mark and shift, a `shifted` screen generated with `transform = "uppercase"` and a `title` screen that title-cases only the `$letters` group. `SPOKEN` is a Devanagari layout with a `[speech.mr]` entry for ख, a matra array on क, an anusvara key, a ZWJ key and backspace. `HANGUL` types the three conjoining jamo of 한.

## Helpers (L84–L157)
`parse` parses a layout and fails the test on errors; `warnings` returns only the warnings with a given ID. `engine` builds an engine from one layout and settings and places the main screen's keys 11 to a row, setting the wheel as the other tests do. `center` finds a key's centre, `tap` presses and releases it, `texts` picks out the inserted (or deleted) texts from the actions, and `toml_list` writes strings as a TOML list.

## case_transform_generates_the_shift_screen (L159–L178)
Test 50. On the generated `shifted` screen, `a` became `A` and records `a` as its source, `ß` became `SS` (full case mapping), the digit and the `!` are unchanged, shift is still there, and no lower-case `a` is left. On the `title` screen only the grouped letter changes, `ǆ` to `ǅ`. The ligature `ﬁ` upper-cases to `FI`.

## a_letter_from_another_script_warns (L180–L191)
Test 51. A Devanagari layout with a Bangla letter `ক` gets `layout-foreign-script` for that key, but not for `क`, the danda (shared through Script_Extensions), the digit or `!` (Common). The Latin layout gets none.

## coverage_warns_for_exemplars_no_key_can_type (L193–L211)
Test 52. A Marathi layout with only `क` is missing many exemplars, `ळ` among them. A layout with every reported text gets no coverage warning, which shows that the check reports exactly what is missing. Without `languages`, nothing is checked.

## labels_starting_with_a_mark_are_flagged (L213–L228)
Test 53. In the Marathi fixture the nukta and the trakar keys are flagged combining, while `क` and the vowel `a` are not. When क's matra wheel opens, the halant element is flagged, and so is every non-empty element, since all are vowel signs.

## hangul_jamo_compose_and_delete_as_one_syllable (L230–L240)
Test 54. Tapping ᄒ, ᅡ and ᆫ types text whose NFC form is the single syllable 한, and one backspace deletes all three jamo at once.

## spoken_names_default_to_the_output (L242–L282)
Test 57. A plain key is spoken as its text; the layout's `[speech.mr]` entry wins for ख; backspace is spoken by its translated label. In क's open wheel, the ि element is spoken as what it types, कि. The anusvara key alone is unpronounceable: with no sources it falls back to its own text, after the Unicode names are loaded it is spoken as DEVANAGARI SIGN ANUSVARA, and after a Marathi CLDR source it is अनुस्वार, since the UI locale comes before `und`. ZWJ, with no Marathi name, gets its Unicode name. A line without a tab is a `speech-source-syntax` error, and an invalid locale is `i18n-invalid-locale`.
