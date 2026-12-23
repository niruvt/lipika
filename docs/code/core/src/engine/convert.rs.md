# core/src/engine/convert.rs

Whole-phrase conversion in the engine (spec §3.1e, milestone J1): what happens after space when the layout's converter cuts readings into segments (the `lattice` engine). The reading itself is still collected by `convert` in `mod.rs`.

## Converting and SegmentState (L1–L35)
A running conversion is a list of segments and the focused one. Each segment keeps its part of the reading, its candidates (best first) and which candidate is chosen; its text is that candidate (or the reading if there are none). The conversion's text is the segments' texts joined, and `lengths` gives each segment's length in characters, which resizing needs.

## segmented, composing and segment_reading (L37–L70)
`segmented` asks the active layout's converter whether it cuts readings. `composing` is what the field shows as composing text: the converted phrase while a conversion runs, otherwise the reading. `segment_reading` asks the converter to cut the reading, keeping given lengths for the first segments; it passes the learning store only when learning is allowed, so with learning off no earlier choice influences the result.

## start_conversion (L72–L81)
Cuts the reading, focuses the first segment, and shows the converted phrase as composing text.

## converting_input (L83–L113)
While a conversion runs, every typed action lands here. Space moves the focused segment to its next candidate, wrapping round. Enter commits the phrase. Any other text commits the phrase and starts a new reading with that text. Backspace ends the conversion and shows the reading again, so the user can edit it. Anything else passes through.

## commit_conversion (L115–L128)
Commits the converted phrase and clears the reading. When learning is allowed, every segment whose chosen candidate was not the first is stored as a learned choice (its reading and text), which counts towards the next save.

## pick_conversion (L130–L154)
A candidate picked from the suggestion bar becomes the focused segment's choice. The focus then moves to the next segment; on the last segment the phrase is committed instead.

## focus_segment and resize_segment (L156–L198)
The candidate bar's arrows: `focus_segment` moves the focus one segment back or forward, stopping at the ends. `resize_segment` makes the focused segment one character shorter or longer, within the reading that is left from its start. The segments before it and the new length are kept fixed and the converter cuts the rest again; earlier segments keep their chosen candidates, and the focus stays on the resized segment.

## conversion_candidates_now and conversion_state (L200–L219)
The focused segment's candidates, which replace the suggestions while a conversion runs, and the conversion as `state()` reports it: each segment's reading and text, and the focus.
