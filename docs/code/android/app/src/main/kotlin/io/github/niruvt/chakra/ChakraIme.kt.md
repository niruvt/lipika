# android/app/src/main/kotlin/io/github/niruvt/chakra/ChakraIme.kt

The input method service: what Android starts when the keyboard is chosen. It owns the engine and carries out the core's actions in the text field.

## Fields and lifecycle (L18–L43)
On creation the hive configuration is read and the engine built; on destruction pending timers are dropped and the engine freed.

## build, loadOptional, loadWords (L45–L102)
Creates the engine from the master file, every layout file and the settings file, then loads the system language's translation catalog, the Unicode names, the emoji list, and the emoji names of the system language and English, if they are there. Every conversion table a layout lists is loaded from the `words/` folder; with suggestions on, every word source a layout lists is loaded from the app's `words/` folder if the file is there; a missing file is skipped and a rejected one logged. Reading the large lists takes time, so the result is compiled once into `lexicon-<install time>-<settings version>.bin` in the app's private storage and loaded from there next time; a new install or changed settings make a new file and remove old ones. A failure is logged and the keyboard shows a short message instead of keys.

## Input views (L104–L134)
Creates the keyboard view. When a text field gets focus, settings changed since the engine was built cause a rebuild; then the field's context is sent. Every cursor change sends the context again, so the core's copy of the text never drifts from the field's (spec §5.2).

## sendContext and purpose (L136–L165)
Sends up to 256 characters before the cursor, the field's purpose (password, number, phone, email, address, normal) from Android's input type, and the field's no-personalised-learning flag.

## apply and fire (L167–L203)
Carries out actions in order: commit, composing text, deletion (by the text's length in UTF-16 units, Android's unit), redrawing after a state change, timers at the time the core asked for, a haptic tap, storing user data, switching input method and hiding. A timer sends a `Timer` event when it fires.

## nextInputMethod and report (L205–L217)
Switches to the next keyboard the way each Android version allows. Errors are logged.
