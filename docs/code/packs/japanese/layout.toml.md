# packs/japanese/layout.toml

The Japanese layout of milestone L1: hiragana and katakana with kanji conversion, built mostly from generated screens so that each variant (濁点, 半濁点, small kana, katakana, 拗音) is derived from the main screen rather than written again, and every derived key keeps the place of the main-screen key it comes from. It lists which keys each screen has and what they type; placement is the shell's. The file was produced once by a small script and is now edited by hand. Line 1, `version = N`, is the pack's version, shared by every hand-written file of the pack (spec §3.1g); the core ignores it.

## [layout] (L4–L11)
ID `japanese`, native name 日本語 with the English display name Japanese, script code `Jpan`, language `ja`, left to right, no swipe. `conversion` makes the keys type into a reading that is converted to kanji: since J1 the `lattice` engine, which converts whole phrases with NAIST-jdic's words and connection costs (`ja-naist-words.txt.gz`, `ja-naist-matrix.txt.gz`) plus the SKK dictionary (`ja-skk-jisyo-l.txt.gz`) for extra vocabulary, all under this pack's `imported/` (sources in `pack.toml`). Space converts the reading into segments and then cycles the focused segment's candidates; the candidate bar moves between segments and resizes them; enter commits; the suggestion bar shows the candidates.

## [inflection] (L14–L98)
One class per okurigana letter of the SKK dictionary. An SKK entry such as `おくr /送/` holds the stem of a verb; its letter names the class, and the class's `starts` lists what the kana after the stem may begin with: `r` allows ら り る れ ろ and っ (送らない, 送った), `k` allows か き く け こ, い and っ (書いた, 行った), `m`, `b` and `n` include ん (読んだ), and so on for every letter the dictionary uses.

## [defaults] and the 拗音 arrays (L100–L109)
Keys have no array unless they say so. The 拗音 (contracted sound) arrays are ゃ, empty, ゅ, empty, ょ in `append` mode, so き swiped up types きゃ; the empty places keep ゅ and ょ where う and お are on the five-element rows, and the shell gives their angle to the neighbours (`share_empty` in its configuration). The katakana twin uses ャ ュ ョ.

## Row keys (L111–L150)
あ か さ た な は ま や ら わ, each a five-element `replace` array of its row in vowel order a i u e o. や has an empty place for yi (no hiragana exists) and archaic ye 𛀁; わ has ゐ, archaic wu 𛄟, ゑ and を. ん is not part of this row.

## ヤ, punctuation, marks and ligature keys (L151–L166)
ヤ is the katakana ヤ row, with archaic yi and ye (𛄠 𛄡) in the places hiragana leaves empty; the katakana screen puts it at the や place. 、 carries 、。「」. The marks key 々 carries the iteration marks ゝ ゞ ヽ ヾ 々 〻 〆. The 合略 key ゟ carries the ligatures Unicode encodes: ゟ ヿ 〼 𪜈 𬼀 𬼂 𬻿.

## 拗音 row keys (L167–L194)
き し ち に ひ み り, each with the 拗音 array.

## Screen keys (L195–L250)
Keys that open screens. 拗音 and its 濁点, 半濁点 and katakana variants open the matching 拗音 screens. 濁点 (゛), 半濁点 (゜) and 小 open their screens for one letter (`after_one`), each with a katakana twin. かな toggles between hiragana and katakana, and 記号 (labelled 123) toggles the symbols screen.

## Function keys (L251–L269)
Backspace, space (long-press shows the layout list), enter, the previous- and next-layout arrows beside space (A6), and emoji.

## [screen.main] (L270–L272)
The ten rows, ん, っ and ー as direct keys (they are frequent), the punctuation, marks and ligature keys, the screen keys and the function keys.

## 拗音 and 記号 (L273–L278)
The 拗音 screen is generated from the main screen: each 拗音 letter takes the place of its row's first key (き at か, し at さ, … り at ら) and all other text keys are dropped. 記号 is written by hand: digits, full-width punctuation and brackets, arithmetic signs, arrows and shapes.

## 拗音 variants (L279–L294)
拗音濁 and 拗音半濁 are generated from the 拗音 screen with the combining 濁点 or 半濁点 and `compose = true`, so only ぎ じ ぢ び (or ぴ) remain, each still with its ゃ ゅ ょ array. 拗音カナ maps the letters to katakana, drops the rest and gives them the katakana array; its 濁点 and 半濁点 screens are generated from it in turn.

## 濁点, 半濁点 and 小 (L295–L303)
濁点 and 半濁点 are generated from the main screen with the combining mark as suffix, `elements = true` and `compose = true`: only letters that compose into one character remain, in the keys' own texts and in their arrays (が … ぼ, ゔ on あ; ぱ … ぽ). Their `map` replaces the 拗音 key by the key opening the matching 拗音 screen. 小 maps letters to small kana, in keys and elements, and drops everything else: ぁ ぃ ぅ ぇ ぉ, ゕ ゖ, っ, ゃ ゅ ょ, ゎ and the small archaic ゐ ゑ を.

## カナ and its variants (L304–L314)
The katakana screen maps every hiragana letter to katakana, in keys and elements, places the ヤ key at や, and replaces each screen key by its katakana twin. Its 濁点 and 半濁点 screens are generated from it the same way as the hiragana ones (ヴ, ヷ ヸ ヹ ヺ appear by composition), and 小カナ maps to small katakana, with ヵ ヶ ヮ and the small archaic ヰ ヱ ヲ ン.
