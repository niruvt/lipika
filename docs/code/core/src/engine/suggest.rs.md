# core/src/engine/suggest.rs

The suggestion bar's candidates (spec §9.2).

## SUGGESTIONS, CONVERSIONS and Candidate (L6–L33)
At most 16 suggestions and 64 conversion candidates. A candidate has the text shown, its kind, the text to delete before the cursor and the text to commit.

## candidates (L35–L96)
After a pick, while its provisional space is the last thing typed, the bar shows the endings of the picked word, if it has any. After a space it predicts the next word. Inside a word it offers completions: learned ones first, then dictionary words and inflected forms together, ranked by how often the user used their stem, then by frequency. If the current word is known (directly or as a stem plus ending) or learned, its endings join, alternating with the completions.

## endings and common_prefix (L98–L127)
Endings are shown as `+ending` (+ला). They rank by how often the user attached that ending to this stem, then by the ending's weight. Picking one deletes only the part of the word that changes (and the provisional space, after a pick) and commits the rest of the new form: घर → घराला commits ाला; मुलगा → मुलग्याला deletes ा and commits ्याला.

## next_words (L129–L154)
Learned bigrams first, then the lexicon's n-gram predictions, no word twice.

## alternate (L156–L172)
Merges two lists by taking one from each in turn, no shown text twice, up to the limit.
