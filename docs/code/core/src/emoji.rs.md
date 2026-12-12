# core/src/emoji.rs

The data behind the emoji screen (spec §3.1f): Unicode's emoji list for categories, order and variants, and CLDR's emoji names and keywords for search. The shell passes both in as bytes, gzip-compressed or not.

## Constants and types (L1–L37)
Search returns at most 64 emojis; recents live in the learning store. Unicode's `Component` group (skin-tone and hair swatches) is not a category. An `Emoji` has its text, its English name from the list and its variants; a `Group` is a category with its emojis. `EmojiData` keeps the groups and, per locale, each emoji's name and keywords.

## add_list (L40–L76)
Reads Unicode's `emoji-test.txt`. A `# group:` line starts a category. Every other non-comment line is `code points ; status # emoji version name`; only `fully-qualified` emojis are kept, the form keyboards should offer. An emoji whose name is another's name plus `: …` right after it (waving hand: light skin tone after waving hand) becomes that emoji's variant, shown by long-press; anything else is a new emoji. A malformed line rejects the file with its line number.

## add_names (L78–L115)
Reads the names of one locale, one emoji per line: the emoji, a tab, its name, a tab, keywords separated by `|`. Keywords are kept in lower case for search. Names add to the locale's earlier names.

## groups, name, search, names_of (L117–L157)
`name` gives an emoji's name in the first locale of the chain that has one. CLDR writes emojis without the variation selector U+FE0F and Unicode's list with it, so both are compared without it. `search` goes through every emoji in list order and scores it: its name starting with the query first, then a keyword starting with it, then the name containing it; English names from the list count too, so English search works in every locale. Results keep list order within a score.

## parse_entry, key, lower (L160–L186)
Reads one list line into the emoji and its name, or nothing for a form that is not fully qualified; `key` drops the variation selector; `lower` lower-cases with Unicode case mapping.
