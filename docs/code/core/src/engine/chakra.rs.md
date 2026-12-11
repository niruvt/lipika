# core/src/engine/chakra.rs

The touch chakra (spec §7.2): a ring of outputs that appears when a consonant key is touched. Sliding the finger toward a slot highlights it, and releasing commits the consonant plus the highlighted sign.

## Imports and ChakraTouch (L1–L16)
A `ChakraTouch` is the chakra of one finger. It records the key, the touch-down point, where the chakra is centred and whether that is at the touch or moved, its radius, its number of directions, whether the finger is inside a moved chakra, and the highlighted slot.

## slot_at (L18–L29)
The core geometry rule. It measures the direction from one point to another. Within the dead radius nothing is highlighted. Beyond it, the angle is taken clockwise from north (screen coordinates grow downwards, so north is negative y) and rounded to the nearest of the ring's slots. The function is public so tests can apply the rules independently of the engine.

## fits and distance (L31–L40)
`fits` tells whether a circle around a point stays inside the keyboard rectangle. `distance` is the straight-line distance between two points.

## open_chakra (L43–L70)
Called on touch-down. There is no chakra in swipe mode, for keys that perform an action or switch screens, or for keys without a chakra template. Otherwise the chakra is centred on the touch-down point. If a chakra of the reported radius would stick out of the keyboard there, it moves to the optical centre the shell reported, so all moved chakras appear in one place (`Moved`). For a moved chakra the engine also notes whether the finger already starts inside it.

## move_chakra (L72–L89)
Called on every move. For a moved chakra, the finger enters it when closer to its centre than r × (1 − h) and leaves it when farther than r × (1 + h), with h the user's hysteresis. Between the two, the previous state holds, so jitter at the edge cannot flip between the rules. Inside a moved chakra the segment under the finger wins: the direction is measured from the chakra's centre. Otherwise the direction is measured from the touch-down point. Both use the dead zone, a fraction of the radius from the user's settings. For a chakra at the touch point the two rules are the same, since the centre is the touch-down point.

## chakra_output (L91–L107)
On release, the key's text plus the highlighted ring entry (or the bare text if nothing is highlighted), normalized to NFC. Empty output commits nothing.

## hysteresis (L109–L111)
The user's hysteresis setting as a single-precision number, the precision of the geometry.
