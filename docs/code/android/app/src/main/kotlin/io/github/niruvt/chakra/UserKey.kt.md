# android/app/src/main/kotlin/io/github/niruvt/chakra/UserKey.kt

The 32-byte key the core encrypts the learning store with (spec §9.4: the shell, not the core, keeps the key).

## Constants (L16–L23)
The Android Keystore, the name of the app's master key in it, where the wrapped user key is kept, and the store file's name.

## get and forget (L25–L35)
Learning data is saved only on Android 6 and later, which have the hardware-backed keystore needed; on older versions `get` gives no key and learning stays in memory. `forget` drops the wrapped key and the data file, so what was learned can never be read again.

## unwrapOrCreate (L37–L57)
The first time, a random 32-byte key is made, encrypted (AES-GCM) with the keystore's master key, and only that wrapped form is stored in the app's preferences. Later it is unwrapped again. The master key never leaves the keystore.

## masterKey (L59–L70)
Finds the keystore's AES-256 key for this app or creates it.
