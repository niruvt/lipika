# core/src/engine/touch.rs

Touch handling: taps, chakras, long-press, screens and the held backspace (spec §7.1, §6.2, §3.1b).

## Imports (L1–L3)
`use super::*` brings in everything from the engine module, including its private types. The layout types describe what a key does and what its long-press does.

## touch_down (L6–L47)
The touched point is hit-tested against the geometry of the active layout's active screen, and the touch is remembered with its key (or none), where it went down, and the dead-zone radius (the chakra radius times the `dead_zone` setting). Touching a key marks it as pressed. Backspace acts at once: it deletes, then asks for a timer at the moment the first repeat is due, and the touch is remembered as the backspace holder. Any other key may open its chakra. Only if no chakra opened and the key has a `long_press`, the engine asks for a timer at `long_press_ms` after the touch: a key whose chakra is open never long-presses, because holding still in the dead zone is how a chakra types its bare letter.

## touch_move (L49–L73)
Leaving the dead zone cancels a pending long-press. After that, a move matters only for a finger with an open chakra: the chakra recomputes its highlight, and when the highlight changes the shell is told to redraw, with selection feedback when a slot becomes highlighted.

## touch_up and release_chakra (L75–L105)
Releasing a touch clears the pressed key. If the touch was holding backspace, or its long-press already fired, the release does nothing more. A chakra commits its output (the consonant with the highlighted sign, or the bare consonant), which counts as typed text for a one-key screen. Any other key performs its tap.

## touch_cancel (L107–L116)
A cancelled touch (the system took it away) ends everything, including an open chakra and a pending long-press, and commits nothing.

## timer (L118–L122)
The shell calls back when a requested time is reached. Due long-presses fire first, then the backspace repeat is checked.

## fire_long_presses and long_press (L124–L163)
Every touch whose long-press time has come is marked as long-pressed (so its release types nothing) and its key's long-press runs. An `action` long-press performs that action, exactly as a tap of an action key would. A `lock` long-press opens the key's screen and locks it. A `keys` long-press opens the key's one-key page, the generated screen `long_press.<key id>`, as a one-key screen.

## repeat_backspace (L165–L178)
If backspace is still held and the repeat is due, the repeat counter goes up, the next repeat is scheduled, and the engine deletes: a word once the repeat is escalated, otherwise per the backspace mode. A timer that arrives early, or after the hold ended, does nothing. Counters and times use saturating arithmetic, which stops at the largest value instead of overflowing, so no input can make the engine panic.

## hit, pick_element, release, is_backspace (L180–L211)
`hit` finds the key ID whose rectangle contains a point and then that key on the active screen; a key absent from the screen is never hit, so touching where it would be does nothing. `pick_element` serves list shells (`PickElement`): it finds the key by ID and commits the chosen element of its array by its mode, which uses up a one-key screen like any typed text; an empty element commits nothing. `release` clears the pressed key if it belongs to the released touch. `is_backspace` tells whether a key's action is backspace.

## tap, perform and action (L213–L257)
A tap first gives tap feedback. A key that opens a screen switches screens and does nothing else. A key with an action performs it; any other key commits its own text (for a key table, its label). Every action key ends a preview mode. Space commits a space, enter a newline (the shell may turn it into the field's editor action), backspace deletes, the input-method and hide keys become their own actions, and the emoji key opens the emoji screen if it is enabled. `next_layout` is handled inside the engine: it switches to the next enabled layout and only tells the shell to redraw. Only a key that types text (a commit) uses up a one-key screen; backspace and the other actions leave it open, so correcting a typo does not lose shift or nukta (spec §7.1).

## open_screen, lock_screen, open_page, go_back, end_one_shot (L259–L300)
Opening a screen remembers the current one and switches. With `after_one` the next typed text returns. With `stay` the screen remains. Pressing the key of the screen already shown goes back for `after_one` and `toggle`, and does nothing for `stay`, unless the screen is locked: a locked screen always goes back when its key is pressed again. Locking opens the screen if needed and keeps it there whatever is typed. A one-key page is opened like an `after_one` screen. Going back returns to the remembered screen, or to `main` if there is none, and clears any lock.
