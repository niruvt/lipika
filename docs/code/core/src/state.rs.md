# core/src/state.rs

## State and its parts (L1–L36)
The logical state a shell reads after `StateChanged` (spec §5.3): the active screen, the pressed key, the open chakra (its key, centre in pixels, whether it sits at the touch or was moved, and the highlighted ring slot), and up to three suggestions with their kind. It holds no drawing information; the shell decides how to show it. Milestone 4 fills in the screen and the pressed key; the chakra and the suggestions come with milestones 5 and 8.
