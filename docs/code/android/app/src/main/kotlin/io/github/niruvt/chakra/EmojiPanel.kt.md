# android/app/src/main/kotlin/io/github/niruvt/chakra/EmojiPanel.kt

The emoji screen as drawn on Android (spec §3.1f). It shows what the core's state says and sends the user's choices back as events; categories, order, variants, names, search results and recents all come from the core.

## Fields (L12–L35)
A tab or popup cell knows its rectangle, its text and what a tap does. The panel remembers the scroll position, whether the recents tab is shown, and the touch in progress. `reset` returns to the top.

## draw (L37–L101)
The top bar has ABC (close the screen), 🔍 (start a search), 🕘 for recently used emojis when there are any, one tab per category (an icon for each Unicode category name, else its first letter; the chosen one is highlighted) and ⌫. Below it, the emojis fill a grid of eight columns that scrolls vertically and is clipped below the bar. A variant popup, when open, covers the top of the grid with the base emoji and its variants.

## touch and tap (L103–L155)
A finger that moves more than a few pixels scrolls the grid instead of picking. Holding an emoji that has variants for 450 ms opens the variant popup. A plain tap acts on the bar, the popup (picking a variant, or closing it when tapped elsewhere) or the grid (picking the emoji). Picks are sent as `PickEmoji`, so the core commits them and keeps recents.

## openVariants, act, label (L157–L187)
`openVariants` lays the base emoji and its variants out in rows of eight. `act` only fixes the type of a tab's action so Kotlin can infer it. `label` draws an emoji or label centred in its cell, shrunk to fit.

## companion (L189–L207)
Grid size, timings and the category icons.
