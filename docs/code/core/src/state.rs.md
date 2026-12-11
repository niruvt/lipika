# core/src/state.rs

## State and its parts (L1–L46)
The logical state a shell reads after `StateChanged` (spec §5.3): the active screen, the pressed key, the open chakra, and up to three suggestions with their kind. The open chakra has its key, its centre in pixels, whether it sits at the touch or was moved, the highlighted slot, and its slots as angle ranges with their text, with consecutive empty slots merged into one range (`SlotRange`: start and end angle in degrees, first and last slot, text). It holds no drawing information; the shell decides how to show it. Suggestions come with milestone 8.
