# core/src/engine/suggest.rs

Works out the suggestions of spec §9.2 from a lexicon and the text before the cursor. The engine decides whether suggestions are on; this file only decides what they are.

## SUGGESTIONS, CONVERSIONS and Candidate (L6–L15)
The core offers up to 16 suggestions and up to 64 conversion candidates, ranked; the shell shows as many as fit its width (user decision). A candidate keeps what the bar shows, its kind, and what picking it does: the text to delete first (the partial word, for a completion) and the text to commit. `conversion` makes the candidate for a conversion result: shown and committed as is, kind `Conversion`.

## candidates (L35–L85)
After a space the candidates are next-word predictions. Otherwise the text must end in a word: then the completions are the words starting with it, the learned ones first (most used first), then the dictionary's (most frequent first) (the word itself is left out, since it is already typed), and, if the word itself is in the lexicon or has been learned, the suffix attachments: the word with each suffix, those the user has attached to this word most often first, then by the suffix list's frequency, shown as one word but committing only the suffix. Anything else (empty text, punctuation at the end) gives nothing.

## next_words (L87–L112)
Splits the text into words: learned bigrams after the last word come first, then the n-grams of the word sources.

## alternate (L114–L130)
Merges completions and suffix attachments (user decision, M8): best completion, best suffix, second completion, second suffix, and so on, until the limit is reached. Their frequencies come from different lists and cannot be compared, so each list keeps its own order. A text already chosen is skipped, so घर + ात and the dictionary word घरात are shown once.
