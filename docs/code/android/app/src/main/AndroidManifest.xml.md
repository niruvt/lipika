# android/app/src/main/AndroidManifest.xml

## Manifest (L1–L33)
Declares the settings screen as the app's launcher entry and the input method service, which only the system may bind to (`BIND_INPUT_METHOD`) and which is described by `res/xml/method.xml`. Backups are off, since user data will be encrypted per device.
