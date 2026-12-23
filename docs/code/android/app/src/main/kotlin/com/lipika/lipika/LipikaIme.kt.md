# android/app/src/main/kotlin/com/lipika/lipika/LipikaIme.kt

The input method service: what Android starts when the keyboard is chosen. It owns the engine and carries out the core's actions in the text field. Since A5 it starts in two steps, so the keyboard appears at once and the slow data arrives a moment later.

## Fields and lifecycle (L23–L58)
Besides the engine, size level and suggestion switch, it keeps the enabled layouts' headers in the user's order (for the layout menu), a build counter, and the emoji data once read. On creation the hive configuration, with every pack's placements, is read and the engine built. On destruction the counter moves on, so a background load still running hands nothing over, pending timers are dropped and the engine freed.

## build (L60–L82)
Reloads the packs' placements into the hive (a pack may have been installed or removed) and forgets the emoji data, since which names to load depends on the enabled layouts. Asks `Prefs.startup` for the enabled layouts' files and a master file listing only them, and creates a first engine from them with learning and suggestions off (so it never writes learning data). It loads only the system language's translations, then reads the layout headers from the engine (`layout_info`, no second parse) and keeps them in the user's order. The keyboard is drawn with this engine straight away. A background thread is started for the rest, tagged with the build counter.

## prepare and handOver (L84–L119)
`prepare` runs on the background thread with an engine of its own (spec §5: one engine per thread at a time). It is created from the same files with the full settings, then gets translations, the Unicode names, conversion tables and lexicons, and the learning data. When done it posts the hand-over to the main thread. `handOver` drops the new engine if the keyboard was rebuilt or destroyed meanwhile. Otherwise it gives the new engine any emoji data already read, switches it to the layout the user chose meanwhile, makes it the engine, frees the first one, and sends the date and the field's context again, so the new engine knows the text. The keyboard view then resets, which sends geometry and wheel again.

## loadTranslations, emojiNeeded, emojiNames and addEmoji (L121–L164)
`loadTranslations` loads the system language's message catalog if the app has one. Emoji data is not loaded at start (spec §3.1f): when the keyboard view sees the emoji screen open without data, `emojiNeeded` notes which packs the enabled layouts come from and, on a background thread, once, reads the emoji list from the installed emoji pack (P3; with no emoji pack there is nothing to read) and the names chosen by `emojiNames`; then it adds them to the current engine on the main thread and redraws, so the emojis appear without reopening the screen. `emojiNames` goes through every installed pack's emoji names files (`role = emoji_names`) and keeps those of the emoji pack (English), of packs with an enabled layout, and of the system language and English wherever they are (spec §3.1g, R1); each locale once. A pack without names adds nothing, silently. `addEmoji` passes the data to an engine, also to the full engine at hand-over.

## loadWords, compileAlone and cacheName (L166–L229)
Every conversion table a layout lists is loaded from where the layout lives: its pack's folder, or the app's `packs/english/` assets for English (`Prefs.wordData`). With suggestions on, each enabled layout's word sources are read (a missing file is logged and skipped), and its lexicon comes from a cache of its own: `lexicon-<layout>-<hash>.bin` in the app's private storage, where the hash (SHA-256) covers the layout file and every word source's name, format, role and bytes. So the cache stays valid across app updates and settings changes and is rebuilt only when that layout's data changes. A missing cache, or one the core refuses (damaged, or an older lexicon format), is rebuilt by `compileAlone`: a temporary engine with only that layout (and the master file) reads the sources and compiles them, and the result is written and loaded. Loading a cache replaces only that layout's lexicon, so the caches add up. Cache files of layouts not loaded this time are removed.

## loadUserData and today (L231–L250)
With learning on and a key available, the saved learning data is decrypted into the engine; data that cannot be read is set aside as `user-data.bin.unreadable` and learning starts afresh. The key is overwritten once handed over. `today` gives the local date as days since 1970.

## Input views (L252–L283)
Creates the keyboard view, or a short message if no engine could be built. When a text field gets focus, settings changed since the engine was built cause a rebuild; then today's local date and the field's context are sent. Every cursor change sends the context again, so the core's copy of the text never drifts from the field's (spec §5.2).

## sendContext and purpose (L285–L315)
Sends up to 256 characters before the cursor, the field's purpose (password, number, phone, email, address, normal) from Android's input type, and the field's no-personalised-learning flag. Each context also says whether the app has text selected (`getSelectedText`), so backspace can delete the selection (spec §6).

## apply and fire (L317–L385)
Carries out actions in order: commit, composing text (during a whole-phrase conversion, `composing` underlines each segment and shades the focused one, from `state().conversion`), deletion (by the text's length in UTF-16 units, Android's unit), redrawing after a state change, timers at the time the core asked for, a haptic tap, storing the encrypted learning data (written to a temporary file and renamed, so a crash never leaves half a file), switching input method and hiding. A timer sends a `Timer` event to the current engine when it fires. `DELETE_SELECTION` commits empty text, which replaces the selection with nothing. `SHOW_LAYOUTS` opens the keyboard view's layout menu; `NEXT_INPUT_METHOD` still switches directly (for keys or physical keyboards that ask for it).

## pickInputMethod, nextInputMethod, report and constants (L387–L414)
Switches to the next keyboard the way each Android version allows. Errors are logged. The constants include the plain settings file used by `compileAlone` and the emoji pack's ID.
