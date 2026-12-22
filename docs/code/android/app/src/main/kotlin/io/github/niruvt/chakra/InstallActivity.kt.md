# android/app/src/main/kotlin/io/github/niruvt/chakra/InstallActivity.kt

The screen behind "Open" on a downloaded pack, and behind "Install from file" in the settings (milestone P3). It shows only dialogs over whatever was on screen.

## onCreate (L20–L32)
Takes the file from the intent and, on a background thread, reads and checks it (`Packs.read`, `Packs.check`); unzipping and the signature check can take a moment for large packs. The answer is shown on the main thread unless the screen was closed meanwhile.

## show (L34–L59)
A refused pack gets a dialog with the reason. An accepted one asks "Install Marathi (2.1 MB)?", or, when an older version is installed, "Update Marathi from version 1 to 2 (…)?". Cancelling closes the screen.

## install (L61–L74)
Stores the pack on a background thread, then says that it is installed (or that storing failed) and offers to delete the downloaded file.

## offerDelete and onActivityResult (L76–L106)
On Android 11 and later, a file known to the system's media store (typical for Downloads) is deleted through Android's own confirmation dialog (`createDeleteRequest`); the app never needs storage permissions for this. A file picked through the document picker is offered for deletion with the app's own question. Anything else is left alone. The screen closes when the system's dialog returns.

## companion (L108–L112)
The request code of the delete dialog and the bytes in a megabyte.
