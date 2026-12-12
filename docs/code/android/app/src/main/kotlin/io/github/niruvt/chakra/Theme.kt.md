# android/app/src/main/kotlin/io/github/niruvt/chakra/Theme.kt

The colour themes, recreated from what Swarachakra offers: each theme is four colours and everything else is derived from them.

## Theme and textOn (L6–L20)
A theme has an ID, a main colour (`primary`, the chakra's slices), a light colour (the highlighted slice), a key colour (`neutral`) and a background. The function-key colour (`special`) is the key colour made 9% brighter, or darker when the key colour is already light. The key outlines use the background, unless it is too close in brightness to the key, see `stroke`. `textOn` picks dark or white text by the fill's perceived brightness.

## Constants, ALL, selected, pressed (L22–L46)
The ten themes: five dark and five light. `selected` returns the stored theme, or the first one. A pressed key is its fill made 8% darker.

## hex, value, shifted, stroke (L48–L79)
Colour arithmetic in HSV (hue, saturation, value). `shifted` moves the brightness value up or down within its range. `stroke` keeps the background as the outline colour when its brightness differs from the key's by at least 0.16; otherwise it uses the background's hue at a brightness 0.16 away from the key, on whichever side stays within range.
