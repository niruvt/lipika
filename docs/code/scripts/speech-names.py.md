# scripts/speech-names.py

Makes `speech/und.tsv`, the Unicode character names that screen readers fall back to (spec §3.1d), from two Unicode data files. It is run by hand when Unicode is updated, for example `python3 -I scripts/speech-names.py UnicodeData.txt DerivedCoreProperties.txt 17.0.0 speech/und.tsv`; the files come from the Unicode Character Database of that version. CI never runs it.

## ranges (L7–L15)
Reads a property file and collects every code point listed with the given property, expanding ranges such as `180B..180F`.

## main (L18–L27)
Only names the engine can use are kept: under the agreed rule, only text made of marks (General_Category Mn, Mc, Me) and invisible characters (Default_Ignorable_Code_Point) falls back to a name. Entries whose name is a placeholder in angle brackets are skipped. The output starts with a comment naming the Unicode version, then one `character<TAB>NAME` line per character.

## Entry point (L30–L31)
Passes the four arguments, the two input files, the version and the output path, to `main`.
