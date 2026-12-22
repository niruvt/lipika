# core/src/lexicon/inflect.rs

The inflection model of spec §9.1a: a word is a stem plus an ending from an ending class. Nothing here knows a language; all knowledge comes from the layout's `[inflection]` classes, Hunspell `.aff` files and suffix lists.

## SUFFIX_CLASS and the data types (L7–L45)
`suffixes` is the class a `suffixes` word source becomes. A **condition** says which stems a rule fits: any stem, a stem ending with one of a list of strings (hand-written classes), or a Hunspell pattern (`.aff` files). A rule's **tail** is either one exact ending or a list of starts for open endings (okurigana). A **rule** says what to strip from the stem, what to add before the ending, its condition, its tail, a weight (its frequency or rank) and whether it is a Hunspell prefix rule. A **class** is a set of rules, attached to the word or separate, and open (applying to every word) or not. The flag mode says how a Hunspell `.dic` line spells its flags: one character each, two characters each (`long`) or comma-separated numbers (`num`).

## Class::from_layout (L47–L78)
Turns a layout class into rules: one per ending, sharing the class's strip, add and condition, ranked by their order (the first listed weighs most); or one rule holding all the starts.

## Rule: ending, fits, apply, stems (L80–L141)
`ending` is the ending a suffix rule shows. `fits` checks the condition. `apply` builds a form from a stem: the stem must fit and end with what is stripped; the form is the stem without it, plus the added letters and the ending, normalised to NFC (a prefix rule puts its letters in front instead). `stems` goes the other way: for a typed word it finds the stems this rule could have made it from, with the ending as typed. For an exact ending the word must end with the added letters and the ending. For starts, every place in the word where the added letters are followed by a listed start is tried. A stem must not be empty, must differ from the word and must fit the condition.

## pattern_fits, Unit, units (L143–L203)
Hunspell conditions are tiny patterns: `.` is any character, `[abc]` one of these, `[^abc]` none of these, anything else itself. The pattern is matched against the end of the stem (the start for prefix rules); a stem shorter than the pattern does not fit.

## flags (L205–L219)
Splits a `.dic` entry's flag text into flag names according to the flag mode.

## read_affixes (L221–L292)
Reads an `.aff` file line by line. `FLAG` sets the flag mode. An `SFX` or `PFX` header (flag, Y/N, count) creates an attached class named by the flag; each rule line (flag, strip, affix, optional condition; `0` means empty, anything after `/` in the affix is ignored) adds a rule with weight 1. For a suffix the affix is the ending; for a prefix it is put in front. A rule line with too few fields rejects the file with its line number. Other directives are ignored.
