# android/app/src/main/kotlin/io/github/niruvt/chakra/EmojiPanel.kt

The emoji screen as drawn on Android (spec §3.1f). It shows what the core's state says and sends the user's choices back as events; categories, order, variants, names, search results and recents all come from the core.

## Fields (L14–L37)
A tab or popup cell knows its rectangle, its text and what a tap does. The panel remembers the scroll position, whether the recents tab is shown, and the touch in progress. `reset` returns to the top.

## Bar and draw (L39–L124)
`Bar` is what the keyboard view hands over for the tray's bottom bar (A6): the rectangles of the layout's emoji, backspace and space keys, and the layout's short name. The top row holds small tabs only: 🕘 for recently used emojis when there are any, and one per category (an icon for each Unicode category name, else its first letter; the chosen one is highlighted). The bottom bar is one key row high and lies exactly where the keyboard's emoji key row is, so the way back sits where the way in was: the back key fills the emoji key's rectangle and shows the layout's short name (हि, म, En; ABC if none), backspace takes the backspace key's rectangle when that key is in the same row and otherwise the bar's right end, and search (🔍) takes the space bar's rectangle. Between the tabs and the bar the emojis fill a grid that scrolls vertically: about one column per 44 dp of width (at least six), cells as tall as they are wide, glyphs at 60 % of the cell. A variant popup, when open, is drawn over its own cells.

## columns and overlaps (L126–L131)
`columns` turns the target cell width of 44 dp into a column count for the current width. `overlaps` says whether two rectangles share a row.

## touch and tap (L133–L185)
A finger that moves more than a few pixels scrolls the grid instead of picking. Holding an emoji that has variants for 450 ms opens the variant popup. A plain tap acts on a tab or a bottom-bar key, the popup (picking a variant, or closing it when tapped elsewhere) or the grid (picking the emoji). Picks are sent as `PickEmoji`, so the core commits them and keeps recents.

## openVariants, act, label (L187–L221)
`openVariants` lays the base emoji and its variants out in cells of the grid's size, centred on the pressed emoji and just above it (as many per row as fit, rows going upward, kept on screen). `act` only fixes the type of a tab's action so Kotlin can infer it. `label` draws an emoji or label centred in its cell at a given share of its height, shrunk to fit.

## companion (L223–L245)
Grid size, timings and the category icons.
