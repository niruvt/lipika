# core/src/engine/touch.rs

Touch handling: taps, screens and the held backspace (spec §7.1, §6.2). The chakra gestures are added in milestone 5.

## Imports (L1–L3)
`use super::*` brings in everything from the engine module, including its private types. The layout types describe what a key does.

## touch_down (L6–L26)
The touched point is hit-tested against the geometry of the active screen, and the touch is remembered with its key (or none). Touching a key marks it as pressed. Ordinary keys act on release, but backspace acts at once: it deletes, then asks for a timer at the moment the first repeat is due, and the touch is remembered as the backspace holder. Backspace does not use up a one-key screen.

## touch_up and touch_cancel (L28–L54)
Releasing a touch clears the pressed key. If the touch was holding backspace, the hold simply ends. Otherwise the key touched at the start performs its tap. A cancelled touch (the system took it away) ends everything and performs nothing.

## timer (L56–L69)
The shell calls back when a requested time is reached. If backspace is still held and the repeat is due, the repeat counter goes up, the next repeat is scheduled, and the engine deletes: a word once the repeat is escalated, otherwise per the backspace mode. A timer that arrives early, or after the hold ended, does nothing. Counters and times use saturating arithmetic, which stops at the largest value instead of overflowing, so no input can make the engine panic.

## hit, release, is_backspace (L71–L86)
`hit` finds the key whose rectangle contains a point. `release` clears the pressed key if it belongs to the released touch. `is_backspace` tells whether a key's action is backspace.

## tap and perform (L88–L120)
A tap first gives tap feedback. A key that opens a screen switches screens and does nothing else. Any other key performs its action: space commits a space, enter commits a newline (the shell may turn it into the field's editor action), backspace deletes, and the layout and input-method keys and hide become their own actions. A text key commits its text. In M4 a chakra key also commits its bare text, since a tap without movement selects nothing on the chakra (spec §7.2). Only a key that types text (a commit) uses up a one-key screen; backspace and the other actions leave it open, so correcting a typo does not lose shift or nukta (spec §7.1).

## open_screen, go_back, end_one_shot (L122–L145)
Opening a screen remembers the current one and switches. With `after_one` the next key returns. With `stay` the screen remains. Pressing the key of the screen already shown goes back for `after_one` and `toggle`, and does nothing for `stay`. Going back returns to the remembered screen, or to `main` if there is none.
