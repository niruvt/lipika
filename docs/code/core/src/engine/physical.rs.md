# core/src/engine/physical.rs

The physical keyboard. M4 handles only backspace; the physical chakra, arrows, chords and numpad arrive in milestone 6, and until then every other key passes through to the app.

## key_down (L5–L21)
A first press resets the repeat counter, and each auto-repeat (`repeat = true`, sent by the operating system while the key is held) adds one. The engine deletes per the backspace mode, or a whole word once escalated. If it knows no text before the cursor, it lets the key pass through, so the app can still delete. A physical backspace marks itself held. A first press goes through `backspace_tap` with the event time, like a tap on the screen key; repeats end the tap logic and delete as before.

## key_up (L23–L30)
Releasing backspace resets the repeat counter. Other keys pass through. Letting go clears the held mark and may ask for the timer of a put-off tap again.
