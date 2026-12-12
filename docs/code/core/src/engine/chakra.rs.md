# core/src/engine/chakra.rs

The touch chakra (spec §7.2): the wheel of a key's array that appears when a key with an array is touched. Sliding the finger toward an element highlights it, and releasing commits that element's output. The wheel's angles come from the shell (`SetWheel`).

## Imports and ChakraTouch (L1–L18)
A `ChakraTouch` is the chakra of one finger. It records the key, the touch-down point, where the chakra is centred and whether that is at the touch or moved, its radius, its element count and start angle, whether the finger is inside a moved chakra, and the highlighted element. `moved` records whether the finger has yet left the dead zone around its touch-down point.

## element_at (L20–L36)
The core geometry rule. It measures the direction from one point to another. Within the dead radius nothing is highlighted. Beyond it, the angle is taken clockwise from up (screen coordinates grow downwards, so up is negative y), the wheel's start angle is subtracted, and the result is rounded to the nearest element. Each element thus covers an equal slice centred on its own angle. The function is public so tests can apply the rules independently of the engine.

## element_ranges (L38–L80)
What `state()` reports about the open array (spec §5.3): each element's angle range in degrees, for the given start angle, with its text. Consecutive empty elements are merged into one empty range, so the shell can draw them as one blank. That includes a run that wraps from the last element back to element 0; its `last` element is then lower than its `first`. Ranges start within 0–360° and may end beyond 360° when they wrap. Each range says whether its text starts with a combining mark; its spoken name is left for the engine to fill in.

## fits and distance (L82–L91)
`fits` tells whether a circle around a point stays inside the keyboard rectangle. `distance` is the straight-line distance between two points.

## open_chakra (L94–L123)
Called on touch-down. There is no chakra in swipe mode, for keys that perform an action or switch screens, or for keys without an array. Otherwise the chakra is centred on the touch-down point, with as many elements as the array and the start angle the shell gave for this key (its per-key override, else the layout's, else 0). If a chakra of the reported radius would stick out of the keyboard there, it moves to the optical centre the shell reported, so all moved chakras appear in one place (`Moved`). For a moved chakra the engine also notes whether the finger already starts inside it.

## move_chakra (L125–L150)
Called on every move. For a moved chakra, the finger enters it when closer to its centre than r × (1 − h) and leaves it when farther than r × (1 + h), with h the user's hysteresis. Between the two, the previous state holds, so jitter at the edge cannot flip between the rules. Inside a moved chakra the segment under the finger wins: the direction is measured from the chakra's centre. Otherwise the direction is measured from the touch-down point. Both use the dead zone, a fraction of the radius from the user's settings. For a chakra at the touch point the two rules are the same, since the centre is the touch-down point. **Movement gate** (spec §7.2 rule 2): until the finger has once moved more than the dead zone from where it touched down, nothing is highlighted by either rule. This matters for a moved chakra drawn under the finger, where the touch-down point alone would otherwise already lie in a slice.

## chakra_output and hysteresis (L152–L165)
On release, with nothing highlighted, the key's own text (a tap). With an element highlighted, the element's output. `hysteresis` gives the user's hysteresis setting as a single-precision number, the precision of the geometry.

## element_output (L168–L184)
The output of one element of a key's array, shared by the wheel and by `PickElement`. An empty element, or one beyond the array, commits nothing. Otherwise the array's mode decides: `append` gives the key's text followed by the element (क + ि = कि), `replace` the element alone (आ). The result is normalized to NFC.
