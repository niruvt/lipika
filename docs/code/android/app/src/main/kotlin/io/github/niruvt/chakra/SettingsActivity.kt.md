# android/app/src/main/kotlin/io/github/niruvt/chakra/SettingsActivity.kt

The app's settings screen, styled after Swarachakra's Material 3 screens with Android's built-in widgets: rounded cards on a light surface, pill-shaped buttons and switches, in the chosen theme's colour.

## Fields, onResume and build (L26–L83)
The screen is rebuilt every time it comes back into view, so a theme picked on the theme screen shows at once. At the top are two filled buttons: enabling the keyboard in the system settings and choosing it. Then three cards. **Layouts:** a hint and the reorderable list. **Typing:** switches for suggestions, swipe typing and learning, the quick-backspace window, and a button that deletes the learned data (its key is forgotten, so the old data can never be read). **Look:** a button to the colour themes, the keyboard height levels and the chakra delay. The Unicode version the core follows closes the page.

## card, accent, filled, outlined, flag, label, hint (L85–L158)
Small builders. A card is a white rounded box with a bold title in the accent colour. The accent is the theme's main colour, or dark grey when that colour is too pale to read on white. Filled buttons use the accent as fill; outlined ones draw it as a thin border and text. A switch writes its setting as soon as it changes.

## heightChoice and delayChoice (L160–L204)
The height levels come from the shell geometry file. The delay is a slider from 0 to 300 ms in 10 ms steps, with its value shown above it.

## quickChoice (L206–L234)
A slider from 100 to 1000 ms in 50 ms steps sets `backspace_quick_ms`, with a line explaining it: taps closer than this delete one character each, and one slower tap on a conjunct offers what to keep. The value is saved when the finger leaves the slider, since each change rebuilds the keyboard.

## orderList and orderRow (L236–L310)
Each layout is a row with a drag handle ≡ and a check box that enables it; the last enabled layout cannot be switched off. Holding the handle lifts the row (it turns translucent and follows the finger, and the page stops scrolling meanwhile); whenever the row has moved a full row's height it swaps places with its neighbour. Letting go puts it in its place and saves the new order, which reaches the core as `layout_order` and so decides the globe key's order.

## dp and companion (L312–L334)
Sizes in density-independent pixels, the slider's range, and the page colours.
