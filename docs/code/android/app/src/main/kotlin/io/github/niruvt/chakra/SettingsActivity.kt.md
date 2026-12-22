# android/app/src/main/kotlin/io/github/niruvt/chakra/SettingsActivity.kt

The app's settings screen, styled after Swarachakra's Material 3 screens with Android's built-in widgets: rounded cards on a light surface, pill-shaped buttons and switches, in the chosen theme's colour.

## Fields, onResume and build (L30–L92)
The screen is rebuilt every time it comes back into view, so a theme picked on the theme screen shows at once. At the top are two filled buttons: enabling the keyboard in the system settings and choosing it; while no language pack is installed (only English), a third, "Add your language", opens the pack page (P3). Then four cards. **Layouts:** a hint and the reorderable list of the app's and the installed packs' layouts. **Language packs:** the installed packs (P3, below). **Typing:** switches for suggestions, swipe typing and learning, the quick-backspace window, and a button that deletes the learned data (its key is forgotten, so the old data can never be read). **Look:** a button to the colour themes, the keyboard height levels and the chakra delay. The Unicode version the core follows closes the page.

## card, accent, filled, outlined, flag, label, hint (L94–L167)
Small builders. A card is a white rounded box with a bold title in the accent colour. The accent is the theme's main colour, or dark grey when that colour is too pale to read on white. Filled buttons use the accent as fill; outlined ones draw it as a thin border and text. A switch writes its setting as soon as it changes.

## heightChoice and delayChoice (L169–L213)
The height levels come from the shell geometry file. The delay is a slider from 0 to 300 ms in 10 ms steps, with its value shown above it.

## quickChoice (L215–L243)
A slider from 100 to 1000 ms in 50 ms steps sets `backspace_quick_ms`, with a line explaining it: taps closer than this delete one character each, and one slower tap on a conjunct offers what to keep. The value is saved when the finger leaves the slider, since each change rebuilds the keyboard.

## orderList and orderRow (L245–L319)
Each layout is a row with a drag handle ≡ and a check box that enables it; the last enabled layout cannot be switched off. Holding the handle lifts the row (it turns translucent and follows the finger, and the page stops scrolling meanwhile); whenever the row has moved a full row's height it swaps places with its neighbour. Letting go puts it in its place and saves the new order, which reaches the core as `layout_order` and so decides the globe key's order.

## packRows, confirmRemove, openPackPage (L321–L359)
The language-pack card lists every installed pack with its native name, version and size on disk, each with a Remove button; removing asks first, switches the pack's layouts off, deletes the pack and redraws the page. Below come "Add a layout", which opens the pack page in the browser with `?installed=<id>:<version>,…` so the page can mark installed packs and updates (the app has no network permission; downloading is the browser's job), and "Install from file".

## pickPackFile, onActivityResult and named (L361–L394)
"Install from file" opens the system file picker (starting in Downloads where Android allows) for pack, plain binary or zip files, since downloaded packs often carry no pack type. A picked file whose name does not end in `.chakra` is refused with a short message; otherwise it is handed to `InstallActivity` with permission to read it. `named` asks the picker's provider for the file's display name.

## dp and companion (L396–L422)
Sizes in density-independent pixels, the slider's range, and the page colours.
