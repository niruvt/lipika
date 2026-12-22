# android/app/src/main/kotlin/io/github/niruvt/chakra/ChakraIme.kt

The input method service: what Android starts when the keyboard is chosen. It owns the engine and carries out the core's actions in the text field.

## Fields and lifecycle (L18–L44)
On creation the hive configuration is read and the engine built; on destruction pending timers are dropped and the engine freed.

## build, loadOptional, loadWords, loadUserData, today (L46–L129)
Creates the engine from the master file, every layout file and the settings file, then loads the system language's translation catalog, the Unicode names, the emoji list, and the emoji names of the system language and English, if they are there. With learning on and a key available, the saved learning data is decrypted into the engine; data that cannot be read is set aside as `user-data.bin.unreadable` and learning starts afresh. The key is overwritten once handed over. Every conversion table a layout lists is loaded from the `words/` folder; with suggestions on, every word source a layout lists is loaded from the app's `words/` folder if the file is there; a missing file is skipped and a rejected one logged. Reading the large lists takes time, so the result is compiled once into `lexicon-<install time>-<settings version>.bin` in the app's private storage and loaded from there next time; a new install or changed settings make a new file and remove old ones. A failure is logged and the keyboard shows a short message instead of keys. Data files are read through `Prefs.data`, which also finds a file the packaging stored without its `.gz` ending, and a word source missing from the app is logged.

## Input views (L131–L162)
Creates the keyboard view. When a text field gets focus, settings changed since the engine was built cause a rebuild; then today's local date and the field's context are sent. Every cursor change sends the context again, so the core's copy of the text never drifts from the field's (spec §5.2).

## sendContext and purpose (L164–L194)
Sends up to 256 characters before the cursor, the field's purpose (password, number, phone, email, address, normal) from Android's input type, and the field's no-personalised-learning flag. Each context also says whether the app has text selected (`getSelectedText`), so backspace can delete the selection (spec §6).

## apply and fire (L196–L242)
Carries out actions in order: commit, composing text, deletion (by the text's length in UTF-16 units, Android's unit), redrawing after a state change, timers at the time the core asked for, a haptic tap, storing the encrypted learning data (written to a temporary file and renamed, so a crash never leaves half a file), switching input method and hiding. A timer sends a `Timer` event when it fires. `DELETE_SELECTION` commits empty text, which replaces the selection with nothing. `SHOW_LAYOUTS` opens the keyboard view's layout menu; `NEXT_INPUT_METHOD` still switches directly (for keys or physical keyboards that ask for it).

## pickInputMethod, nextInputMethod and report (L244–L269)
Switches to the next keyboard the way each Android version allows. Errors are logged.
