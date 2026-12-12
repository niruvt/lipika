# core/tests/m8b.rs

Acceptance test 58 of milestone 8b (spec §3.1e): conversion with the built-in `table` engine.

## Constants and helpers (L1–L89)
A small pinyin table (ni → 你, 尼; nihao → 你好; hao → 好) and a layout with the keys n, i, h, a, o, backspace, space and enter that declares the `table` engine; `layout` can name another engine. `engine` loads the table and places the keys in a row; `tap` presses a key; `shown` reads the suggestions; `composing` finds the last composing text among the actions.

## keys_build_a_reading_and_candidates_commit (L91–L112)
Typing n and i builds the reading "ni" as composing text and commits nothing. The candidates are 你 and 尼 by frequency, then 你好 from the longer reading. Picking 尼 commits it and clears the reading.

## backspace_space_and_enter_follow_the_reading (L114–L140)
Backspace shortens the reading (nih → ni). Space commits the first candidate without a space; enter commits the reading as typed (ha). With no reading, space types a space and backspace deletes text again; removing the last character of a reading leaves empty composing text.

## the_reading_survives_its_own_context_and_ends_when_the_cursor_moves (L142–L160)
A `Context` whose text ends with the reading (the shell echoing its composing text) keeps the reading and its candidates. Any other text ends composing with `FinishComposing` and clears the candidates.

## unknown_engines_and_bad_tables_are_rejected (L162–L177)
A layout naming `rime` is rejected with `layout-unknown-conversion-engine`; a table line without a frequency gives `conversion-source-syntax`.
