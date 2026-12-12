# core/tests/arrays.rs

Acceptance tests 36–41 of spec §13: array lengths, the old ring fields, wheel angles from `SetWheel`, `PickElement`, empty elements, merged ranges, modes, and inline arrays.

## Constants and helpers (L1–L147)
The Marathi fixture as text, a key size and a roomy keyboard area. `layout_text` writes a small layout around given tables and screen keys. `parse` returns the layout or the error IDs, and `rejected_with` expects a given error. `engine` builds an engine and reports a grid of 100-pixel keys, eleven per row in listed order, so the Marathi keys sit where their old rows had them. `wheel` sends `SetWheel` with a start angle and per-key overrides, and `marathi` is the Marathi engine with the fixture's old angles (−18°, and 90° for the quote key). `center` and `toward` give a key's centre and a point 50 pixels from it at an angle (degrees clockwise from up). `swipe` presses a key, optionally slides toward an angle, releases, and returns what was committed. `highlight` slides toward an angle and reads the highlighted element before cancelling. `elements_of` writes a list of repeated elements.

## Test 36: array lengths and old fields (L149–L184)
Arrays with 2, 10 and 12 elements parse; 1 or 13 elements are rejected, as a template and as an inline list, and so is an array whose every element is empty. The old names (`[chakra.…]`, `ring`, `directions`, `start_angle`, and `chakra` on a key) are rejected as unknown fields. The plain list on a key gives the same array as `{ elements = [ … ] }`.

## Test 37: SetWheel (L186–L195)
Without `SetWheel`, a wheel starts at 0°: straight up selects element 0, straight down element 5. After `SetWheel` with −18°, a swipe straight right selects element 3 and straight left element 8. A tap types the key's own text.

## Test 37a: a per-key angle and PickElement (L197–L211)
The quote key's per-key angle of 90° splits its 2-element array into right (”) and left (“) halves; a tap types ". `PickElement` commits an element by number without any wheel: element 2 of क's `append` array gives कि, element 1 of अ's `replace` array gives आ, and empty element 0 commits nothing.

## Test 38: empty elements (L213–L230)
Swiping into the empty element of अ (where halant sits on consonants) commits nothing. With halant removed from the matra template, swiping to element 0 commits nothing, and every other element still gives exactly what it gave before: removing one element moves no other.

## Test 39: merged ranges (L232–L273)
A 5-element array `["", "a", "", "", "b"]` reports four ranges, with elements 2–3 merged into one empty range of 144°. A 4-element array `["", "a", "b", ""]` merges its last and first elements across the top into one empty range from 225° to 405°.

## Test 40: modes (L275–L290)
On Marathi, the `append` template gives क + ि and अ's inline `replace` array gives आ. In a small layout, a key's own `mode` overrides its template's, an `append` template appends, and a template without a mode replaces.

## Test 41: inline arrays and templates (L292–L306)
The same array written as a template and inline gives equal model values and the same output in every direction.
