# core/src/engine/physical.rs

The physical keyboard. M4 handles only backspace; the physical chakra, arrows, chords and numpad arrive in milestone 6, and until then every other key passes through to the app.

## key_down (L4–L18)
A first press resets the repeat counter, and each auto-repeat (`repeat = true`, sent by the operating system while the key is held) adds one. The engine deletes per the backspace mode, or a whole word once escalated. If it knows no text before the cursor, it lets the key pass through, so the app can still delete.

## key_up (L20–L26)
Releasing backspace resets the repeat counter. Other keys pass through.
