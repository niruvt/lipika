# core/src/engine/chakra.rs

The touch chakra (spec §7.2): a ring of outputs that appears when a key with a ring is touched. Sliding the finger toward a slot highlights it, and releasing commits that slot's output.

## Imports and ChakraTouch (L1–L17)
A `ChakraTouch` is the chakra of one finger. It records the key, the touch-down point, where the chakra is centred and whether that is at the touch or moved, its radius, its slot count and start angle, whether the finger is inside a moved chakra, and the highlighted slot.

## slot_at (L19–L35)
The core geometry rule. It measures the direction from one point to another. Within the dead radius nothing is highlighted. Beyond it, the angle is taken clockwise from up (screen coordinates grow downwards, so up is negative y), the ring's start angle is subtracted, and the result is rounded to the nearest slot. Each slot thus covers an equal slice centred on its own angle. The function is public so tests can apply the rules independently of the engine.

## slot_ranges (L37–L77)
What `state()` reports about the open ring's slots (spec §5.3): each slot's angle range in degrees with its text. Consecutive empty slots are merged into one empty range, so the shell can draw them as one blank. That includes a run that wraps from the last slot back to slot 0; its `last` slot is then lower than its `first`. Ranges start within 0–360° and may end beyond 360° when they wrap.

## fits and distance (L79–L88)
`fits` tells whether a circle around a point stays inside the keyboard rectangle. `distance` is the straight-line distance between two points.

## open_chakra (L91–L119)
Called on touch-down. There is no chakra in swipe mode, for keys that perform an action or switch screens, or for keys without a ring. Otherwise the chakra is centred on the touch-down point. If a chakra of the reported radius would stick out of the keyboard there, it moves to the optical centre the shell reported, so all moved chakras appear in one place (`Moved`). For a moved chakra the engine also notes whether the finger already starts inside it.

## move_chakra (L121–L139)
Called on every move. For a moved chakra, the finger enters it when closer to its centre than r × (1 − h) and leaves it when farther than r × (1 + h), with h the user's hysteresis. Between the two, the previous state holds, so jitter at the edge cannot flip between the rules. Inside a moved chakra the segment under the finger wins: the direction is measured from the chakra's centre. Otherwise the direction is measured from the touch-down point. Both use the dead zone, a fraction of the radius from the user's settings. For a chakra at the touch point the two rules are the same, since the centre is the touch-down point.

## chakra_output (L141–L163)
On release, with nothing highlighted, the key's own text (a tap). With a slot highlighted, an empty slot commits nothing. Otherwise the ring's mode decides: `append` gives the key's text followed by the slot's text (क + ि = कि), `replace` the slot's text alone (आ). The result is normalized to NFC.

## hysteresis (L165–L167)
The user's hysteresis setting as a single-precision number, the precision of the geometry.
