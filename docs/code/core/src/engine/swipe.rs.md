# core/src/engine/swipe.rs

Swipe paths and the swipe decoder (spec §7.3, §9.3). Everything is plain arithmetic on points: no clock, no I/O.

## Constants (L7–L15)
A path keeps at most 1000 points and ignores moves shorter than 2 px, so a long or jittery swipe cannot grow without bound. Three alternatives are kept besides the top word. Paths are compared at 32 evenly spaced points. At most 4000 candidate words are scored, which is the decoder's time cap (the core has no clock, so the cap is a count). A word is considered only if its first key lies within 1.5 key sizes of where the finger went down and its last key within 2 key sizes of where it lifted. The weights decide how much shape counts against position and how much a frequent word is favoured.

## Path (L17–L46)
A path is the list of points the finger passed and the list of keys it crossed (a key is added only when it differs from the previous one). `add` applies the limits above. `length` is the distance travelled. `is_swipe` is the spec's rule: the path crossed at least two keys.

## Board and its methods (L48–L100)
The board maps each key's text (normalised to NFC) to the centre of its rectangle, and takes the median key size (the smaller of width and height) as the unit for all distances, so the decoder works the same at any screen size. `segment` turns a word into its ideal path: it walks the word, each time taking the longest key text the rest of the word starts with (a key may type several characters), and records that key's centre; a repeated key adds no new point. A word that some part of cannot be typed on this board gives no path. `near` lists the keys whose centres lie within a number of key sizes of a point.

## decode (L102–L139)
The drawn path is resampled once. For every key near the start, the lexicon's words beginning with that key's text are read in order, until the candidate cap is reached. A word is skipped if it cannot be segmented, has fewer than two key points, or ends too far from where the finger lifted. Each remaining word gets a score, lower being better: the location distance (how far apart the drawn and ideal paths are, point by point, in key sizes), plus half the shape distance (the same comparison after both paths are centred and scaled to the same size, so only the shape counts), minus a small bonus that grows with the logarithm of the word's frequency. The words are sorted by score, ties broken alphabetically so the result never depends on chance, and the best four are returned. An empty lexicon gives an empty list, which the engine treats as a failed swipe.

## length, resample, normalize, mean_distance (L141–L210)
`length` adds up the straight steps of a path. `resample` walks along the path and places 32 points at equal distances along it, whatever the original spacing; a path of one point (or no length) becomes 32 copies of that point. `normalize` moves a path's centre to the origin and divides by the larger side of its bounding box. `mean_distance` is the average distance between corresponding points of two paths.
