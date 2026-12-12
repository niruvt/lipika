# android/app/src/main/kotlin/io/github/niruvt/chakra/KeyboardView.kt

The keyboard on screen: draws the current screen's keys and the open wheel, and turns finger movements into core events. All decisions (what a touch means, which element is chosen, where the wheel goes) are the core's; the view only measures, draws and forwards.

## DrawnKey (L17–L24)
A key as drawn: ID, rectangle, the text to show, whether it is a function key, whether its array appends to its text, and its text.

## Host and fields (L26–L90)
The view talks to the input method through `Host`: the engine, the size level, whether suggestions are on, applying actions and reporting errors. With suggestions on, while an emoji search is typed, or on a layout with a conversion engine (whose candidates appear there), a bar 5% of the screen height sits above the keys. It caches each layout's JSON and remembers for which layouts the wheel and for which screens and sizes the geometry were already sent. The swipe trail is a drawing path, the finger it follows (or -1) and a thick round-ended stroke.

## reset and refresh (L92–L124)
`refresh` reads the state, places the active screen's keys, sends `SetWheel` once per layout and `SetGeometry` once per layout, screen, width and size level, then asks Android to measure and redraw. `reset` forgets everything after the engine was rebuilt.

## place and drawn (L126–L176)
Finds the grid for the screen (the symbols grid on the layout's symbols screen) and puts each key in the slot of its ID, or, for a generated key, in the slot of its source key (spec §3.1b), so a nukta or rafar screen keeps every letter where its base letter was. Keys without a slot are not shown, nor is the emoji key while the emoji screen is switched off. Rectangles are in pixels: fractions of the view width and the screen height, moved down by the suggestion bar. The label is the key's label, else its text, else a symbol for its action or ⇧ for a screen key; a label starting with a combining mark gets a dotted circle ◌ (spec §3.1d).

## Measuring (L178–L192)
The view is as tall as the grid; a change of width sends the geometry again.

## onTouchEvent (L194–L255)
While the emoji screen is open (and no search is being typed), every touch goes to `EmojiPanel`. A touch that starts in the suggestion bar is handled by `strip`. Every other pointer goes to the core as down, move, up or cancel with Android's pointer ID and event time (the same clock timers use). The returned actions are applied, then the view reads the state again and redraws. When swipe typing is switched on in the settings, the first finger down starts a fresh trail, its moves extend it, and lifting or cancelling clears it. The trail is only drawn; the core decides alone whether the movement was a swipe.

## strip, drawStrip, stripItems (L257–L333)
The bar shows the items of `stripItems`: normally the suggestions; during an emoji search a ✕ that ends the search, the query, and the results, which a tap picks. It shows the suggestions in ranked order, each in a cell as wide as its text (but at least a sixth of the width), as many as fit the width (user decision); the rest are not shown. A finger that goes down in a cell and comes up still in the bar picks that suggestion (`PickSuggestion`); the core decides what the pick types. The bar draws the texts from the state, divided by short lines.

## onDraw and drawLabel (L335–L374)
With the emoji screen open, the view draws the panel instead of the keys. Keys are rounded rectangles: darker for function keys, lighter for the pressed key. Labels are sized to the key and shrunk to fit its width. While a finger is being followed, its trail is drawn over the keys.

## drawWheel (L376–L412)
Draws the open array as a wheel around the centre the core chose. Angles follow the core: 0° is up and angles grow clockwise; Android's arcs start at the right, so 90° is subtracted. Each element range gets a dividing line and its text halfway out; for an appending array the key's text is shown in front (क with ा shows का). The highlighted range is filled, and the key's label sits in the centre.

## companion and str (L414–L447)
Colours, sizes and the action symbols. `str` reads a JSON field as text, treating null as empty; Android's `optString` would return the word "null".
