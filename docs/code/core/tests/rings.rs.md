# core/tests/rings.rs

Acceptance tests 36–41 of spec §13 (milestone 5b): ring slot counts, start angles, empty slots, merged ranges, modes, and inline rings.

## Constants and helpers (L1–L130)
The Marathi fixture as text, a key size and a roomy keyboard area. `layout_text` writes a small layout around given header lines, tables and row keys. `parse` returns the layout or the error IDs, and `rejected_with` expects a given error. `engine` builds an engine from a one-layout master file and reports a grid of 100-pixel keys with a margin. `center` and `toward` give a key's centre and a point 50 pixels from it at an angle (degrees clockwise from up). `swipe` presses a key, optionally slides toward an angle, releases, and returns what was committed. `highlight` slides toward an angle and reads the highlighted slot before cancelling. `ring_of` writes a ring of repeated entries.

## Test 36: slot counts (L132–L165)
Rings of 2, 10 and 12 slots parse. Slot counts of 1 or 13 are rejected as out of range, whether set on the layout or on the ring. A ring of the wrong length and a ring whose every slot is empty are rejected.

## Test 37: layout values (L167–L176)
In the Marathi layout, a consonant's ring inherits 10 slots at −18°. A swipe straight right selects slot 3, straight left slot 8, and a tap types the consonant itself.

## Test 37a: a ring's own values (L178–L184)
The quote key's 2-slot ring at 90° ignores the layout's values: right types ”, left types “, and a tap types `"`.

## Test 38: empty slots (L186–L198)
Swiping into अ's empty slot 0 commits nothing. A copy of the Marathi layout whose matra ring has slot 0 emptied commits nothing there, while every other slot commits exactly what the full ring commits.

## Test 39: merged ranges (L200–L241)
A 5-slot ring `["", "a", "", "", "b"]` reports four ranges, with slots 2–3 merged into one empty range of 144°. A 4-slot ring `["", "a", "b", ""]` merges its last and first slots across the top into one empty range from 225° to 405°.

## Test 40: modes (L243–L258)
In Marathi, the `append` matra ring on क gives कि and the `replace` ring on अ gives आ. A key's own `mode = "replace"` overrides its template's `append`, and a template without a mode replaces.

## Test 41: inline rings and templates (L260–L274)
The same ring written as a template and inline on a key resolves to the same ring and commits the same in every direction.
