# core/src/engine/chakra.rs

The touch chakra (spec §7.2): the wheel of a key's array that appears when a key with an array is touched. Sliding the finger toward an element highlights it, and releasing commits that element's output. The wheel's angles come from the shell (`SetWheel`).

## Imports and ChakraTouch (L1–L19)
A `ChakraTouch` is the chakra of one finger. It records the key, the touch-down point, where the chakra is centred and whether that is at the touch or moved, its radius, its element count and start angle, whether this key shares its empty slices (`shared`, from `SetWheel.share_empty`), whether the finger is inside a moved chakra, and the highlighted element. `moved` records whether the finger has yet left the dead zone around its touch-down point.

## element_at (L21–L37)
The core geometry rule. It measures the direction from one point to another. Within the dead radius nothing is highlighted. Beyond it, the angle is taken clockwise from up (screen coordinates grow downwards, so up is negative y), the wheel's start angle is subtracted, and the result is rounded to the nearest element. Each element thus covers an equal slice centred on its own angle. The function is public so tests can apply the rules independently of the engine.

## shared_ranges (L39–L96)
The wheel of a key whose empty elements give their angle away (spec §7.2, "shared empty slices"), used for Japanese や `[や, "", ゆ, "", よ]`. If no element or every element is empty, nothing is shared and the plain ranges are used. Otherwise each filled element should get an equal share, 360° divided by the number of filled elements, and every share must still contain the element's own equal slot, so a swipe learnt on か く こ lands on や ゆ よ too. Laying the equal shares side by side from some starting angle, each slot puts a lower and an upper bound on that angle; the function collects these bounds and, if they leave room, starts at the middle of the room. For や ゆ よ on five slots this gives three slices of 120°. If no starting angle works (the filled elements are bunched together), each empty slot is instead split half and half between the filled neighbours on either side. Either way only filled elements get ranges, so nothing on the wheel is dead.

## range_at (L98–L114)
Finds the element under the finger when ranges are uneven. Within the dead radius nothing is chosen. Otherwise the direction, clockwise from up, is matched against each range, measuring around the circle so that a range crossing 0° still works.

## element_ranges (L116–L158)
What `state()` reports about the open array (spec §5.3): each element's angle range in degrees, for the given start angle, with its text. Consecutive empty elements are merged into one empty range, so the shell can draw them as one blank. That includes a run that wraps from the last element back to element 0; its `last` element is then lower than its `first`. Ranges start within 0–360° and may end beyond 360° when they wrap. Each range says whether its text starts with a combining mark; its spoken name is left for the engine to fill in.

## fits and distance (L160–L169)
`fits` tells whether a circle around a point stays inside the keyboard rectangle. `distance` is the straight-line distance between two points.

## open_chakra (L172–L202)
Called on touch-down. There is no chakra in swipe mode, for keys that perform an action or switch screens, or for keys without an array. Otherwise the chakra is centred on the touch-down point, with as many elements as the array and the start angle the shell gave for this key (its per-key override, else the layout's, else 0). It also notes whether the shell listed this key in `share_empty`. If a chakra of the reported radius would stick out of the keyboard there, it moves to the optical centre the shell reported, so all moved chakras appear in one place (`Moved`). For a moved chakra the engine also notes whether the finger already starts inside it.

## move_chakra (L204–L237)
Called on every move. For a moved chakra, the finger enters it when closer to its centre than r × (1 − h) and leaves it when farther than r × (1 + h), with h the user's hysteresis. Between the two, the previous state holds, so jitter at the edge cannot flip between the rules. Inside a moved chakra the segment under the finger wins: the direction is measured from the chakra's centre. Otherwise the direction is measured from the touch-down point. For a key with shared empty slices, the direction is matched against `shared_ranges` with `range_at` instead of the equal slices. Both use the dead zone, a fraction of the radius from the user's settings. For a chakra at the touch point the two rules are the same, since the centre is the touch-down point. **Movement gate** (spec §7.2 rule 2): until the finger has once moved more than the dead zone from where it touched down, nothing is highlighted by either rule. This matters for a moved chakra drawn under the finger, where the touch-down point alone would otherwise already lie in a slice.

## chakra_output and hysteresis (L239–L252)
On release, with nothing highlighted, the key's own text (a tap). With an element highlighted, the element's output. `hysteresis` gives the user's hysteresis setting as a single-precision number, the precision of the geometry.

## element_output (L255–L271)
The output of one element of a key's array, shared by the wheel and by `PickElement`. An empty element, or one beyond the array, commits nothing. Otherwise the array's mode decides: `append` gives the key's text followed by the element (क + ि = कि), `replace` the element alone (आ). The result is normalized to NFC.
