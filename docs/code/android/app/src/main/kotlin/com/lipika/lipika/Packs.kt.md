# android/app/src/main/kotlin/com/lipika/lipika/Packs.kt

Installed language packs (spec §3.1g, milestone P3): where they live, how a downloaded pack is checked, and how it is stored and removed. The app has no network permission; packs reach it only as files the user opens.

## InstalledPack and PackCheck (L1–L25)
An installed pack as the settings screen shows it: id, native name, version, size on disk and its layout files. `PackCheck` is the outcome of checking a file: accepted (the pack as the core describes it, its unzipped files, and the download's size) or refused with a reason for the user.

## Constants, root, dir, file (L26–L39)
The pack file type, the asset holding the trusted public key, and limits that keep a hostile file from exhausting memory: at most 64 MB downloaded, 256 MB unpacked, 260 entries. Packs live in the app's private storage, one folder per pack (`files/packs/<id>/`); `file` reads one file of a pack, or nothing if it is not there.

## installed (L41–L60)
Lists the installed packs by reading each folder's `pack.toml` (kept at install) through the core's TOML reader, with their layout files and emoji names files (by role); a folder without a readable manifest, or one whose name starts with a dot (an install in progress), is skipped.

## trustedKeys (L62–L70)
Reads the public key(s) built into the app from `keys/pack-public-key.hex` (one 64-digit hex key per line) and returns them as 32-byte keys in a row. Without the file, there is no key and every pack is refused.

## read and unzip (L72–L120)
`read` copies the opened file into memory, giving up past 64 MB. `unzip` unpacks it in memory, refusing folders, names with slashes or a leading dot, repeated names, too many entries or too much unpacked data; nothing is written to storage before the core has checked the pack.

## check (L122–L139)
Unzips, takes out `pack.toml` and `pack.sig`, and passes them, the remaining files and the trusted keys to the core's `check_pack`. If the core refuses, the reason shown is the core's own message texts (one per problem). Not a zip, or no manifest or signature, means "not a lipika language pack"; no built-in key means the app cannot check packs at all.

## install, remove and pageUrl (L141–L176)
`install` writes every file of the accepted pack into a hidden staging folder, then swaps it in for the installed version (moved aside, then deleted), so a failure never leaves half a pack; a newer version simply replaces the older. It then tells the preferences that packs changed, so the layout list is read again and the keyboard rebuilds. `remove` first switches off the pack's layouts, then deletes its folder. `pageUrl` is the pack page's address with `?installed=<id>:<version>,…` for the installed packs.
