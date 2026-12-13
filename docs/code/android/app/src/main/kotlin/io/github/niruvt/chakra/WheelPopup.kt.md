# android/app/src/main/kotlin/io/github/niruvt/chakra/WheelPopup.kt

The chakra as Swarachakra draws it, in a popup window above the keyboard so it can reach over the app.

## Wheel (L16–L23)
What to draw: the open array from the state, its centre in keyboard coordinates, the radius, the key's label for the middle and the text shown in front of each element (for appending arrays).

## WheelPopup, setTheme, show, hide (L25–L67)
The popup never takes touches (the keyboard keeps receiving them) and may extend outside its window. `show` places it from the top of the screen down to the bottom of the keyboard, at the keyboard's left edge, so a point in keyboard coordinates is drawn lower by the keyboard's distance from the screen top. `hide` removes it.

## onDraw (L69–L113)
A light grey disc of the full radius lies under the slices, so a 1° gap between slices shows as a thin divider. Each element range is a slice in the theme's main colour, the highlighted one in its light colour. Angles follow the core: 0° is up and angles grow clockwise; Android's arcs start at the right, so 90° is subtracted. Labels sit at 0.35 of the radius from the centre at 0.15 of the radius in size, shrunk to fit their slice's width there, in a colour readable on the slice. A white centre of 0.18 of the radius carries the key's label in black at 0.20 of the radius. These proportions are Swarachakra's. The drawing position is taken from where the popup and the keyboard actually are on the screen, measured at every draw, not from the requested popup position: Android may place the popup below the status bar or shift it, and the chakra still lands on the key.

## draw and companion (L115–L138)
`draw` centres a label at a point, shrinking it to the room it has. The companion holds the colours and proportions.
