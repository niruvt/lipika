# core/src/conversion.rs

Conversion engines (spec §9.5): turning a typed reading into candidates. One engine exists, the table.

## Segment, Converter and converter (L1–L40)
A converter takes sources and answers candidates for a reading. Since J1 it may also cut a reading into **segments** (`Segment`: a part of the reading and its candidates, best first): `segmented` says whether it does, and `segments` cuts a reading, keeping given character lengths for the first segments and using the learning store to promote learned choices. Their default (for `table`) is one segment holding the whole reading with its ordinary candidates. `converter` makes the engine a layout declares (`table` or `lattice`), giving it the layout's inflection classes.

## Table, with_classes, add_plain, okuri_candidates (L42–L94)
The table keeps readings with their candidates and frequencies, and separately the SKK entries with okurigana: a reading stem, the okurigana letter (the class name) and the candidate. `with_classes` remembers each layout class's starts. `okuri_candidates` splits a reading at every place into a stem and an ending: if the stem has okurigana entries and the ending begins with one of the starts of the entry's class, the candidate is the entry plus the ending as typed (おく + らなかった → 送らなかった); an ending not allowed by the class gives nothing.

## syntax, table_rows (L96–L116)
Reads the tab-separated form: reading, candidate, frequency per line; a bad line rejects the source with its line number.

## skk_rows and is_skk (L118–L157)
Reads SKK lines `reading /candidate/candidate/`: comments start with `;`, annotations after `;` inside a candidate are dropped. A reading ending in a lowercase ASCII letter after non-ASCII text is an okurigana entry; the letter is its class. A source is SKK if its first real line has no tab and contains ` /`.

## add_source (L159–L183)
Unpacks the source (gzip allowed, size limited), then reads it as SKK or as a table. SKK candidates get descending frequencies by their order.

## candidates (L185–L215)
Exact readings first, then okurigana splits, then longer readings that start with what is typed; each group by frequency, no candidate twice, up to the limit.
