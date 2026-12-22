# core/src/lexicon/mod.rs

A layout's lexicon: words with frequencies, the ending classes and which words name them, and n-grams. It answers the questions suggestions, swipe decoding and learning ask.

## Modules, exports and constants (L1–L20)
The cache, the inflection model and the readers. `MAX_CONTEXT` is the longest n-gram context used; `MAX_CUT`, `STEMS_PER_CUT` and `FORMS_PER_STEM` bound the work of completing inflected forms.

## Form and Analysis (L22–L36)
A form is an inflected word with its stem, its ending, the stem's frequency and the ending's weight. An analysis is a typed word explained as a stem, a class and an ending.

## Lexicon, for_layout, seed (L38–L60)
Besides words and n-grams the lexicon holds the classes each word names (from `freq` files), the raw Hunspell flags of `.dic` entries with the flag mode to read them, and the classes themselves. `for_layout` makes an empty lexicon holding the layout's hand-written classes (`seed`).

## add (L62–L142)
Reads one word source. An `affixes` source is an `.aff` file: its classes and flag mode are added. Otherwise the entries are read with their class text. For words, an entry's class text is kept as Hunspell flags (for `.dic` files) or as a comma-separated list of class names (for `freq` files), and the words are merged by frequency as before. A `suffixes` source becomes the open, attached class `suffixes`: each suffix is an ending, and a repeated one adds up its frequency. N-grams are merged as before. Entries the layout cannot type are dropped.

## len, is_empty, frequency, suffix_frequency, classes_of (L144–L187)
`suffix_frequency` is the weight of an ending of the `suffixes` class. `classes_of` lists the classes a stem belongs to: those it names, its Hunspell flags that are known classes, and every open class.

## forms and forms_of (L189–L219)
All attached forms of a stem: every rule of its classes applied to it, the stem itself and repeats left out, ordered by the ending's weight. `forms_of` can leave out open classes; completions do, since an open class would add every form of every word.

## analyse and is_known (L221–L247)
`analyse` tries every rule of every class on a typed word and keeps the explanations whose stem is a dictionary word belonging to that class (any word, for an open class); longer stems first. A word is known if it is in the dictionary or can be explained this way.

## complete_forms and endings (L249–L279)
`complete_forms` offers inflected forms that continue what is typed, even where the stem changes (मुल → मुलग्याला): it takes the stems that start with the typed text and with it shortened by up to four characters, at most 32 per step, skips the typed word itself (whose forms are offered as endings), and keeps those forms of named classes that start with the typed text; the best by stem frequency, then ending weight. `endings` are all attached forms of a word, for the suggestion bar.

## ngram_frequency, complete, starting_with (L281–L308)
Lookups by n-gram, by prefix (ranked by frequency) and words starting with a prefix in alphabetical order (for swipe decoding).

## next_words (L310–L330)
Predictions after the context: the longest matching n-gram context first, then shorter ones, each level by frequency, no word twice.

## words and ngrams (L332–L339)
Iterators for the cache.

## merge and prune (L341–L359)
Adds entries the layout can type, summing frequencies, and keeps at most the entry limit, dropping the least frequent.

## fits and typable (L361–L383)
An entry fits if every character (after decomposition) can be typed by some key, array element or physical-key output of the layout.
