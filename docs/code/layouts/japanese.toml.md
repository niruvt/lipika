# layouts/japanese.toml

The Japanese prototype layout of milestone L1: hiragana and katakana, built mostly from generated screens so that each variant (濁点, 半濁点, small kana, katakana) is derived from the main screen rather than written again. It lists which keys each screen has and what they type; placement is the shell's. The file was produced once by a small script and is now edited by hand.

## [layout] and [defaults] (L3–L13)
ID `japanese`, native name 日本語 with the English display name Japanese, script code `Jpan`, language `ja`, left to right, no swipe. No word source yet (kanji conversion awaits the user's approval, see `docs/gaps.md`). Keys have no array unless they say so.

## [array.yoon] and [array.yoon_kata] (L15–L21)
The 拗音 (contracted sound) arrays: ゃ, empty, ゅ, empty, ょ in `append` mode, so き swiped up types きゃ. The empty places keep ゅ and ょ where う and お are on the five-element rows; the shell can give their angle to the neighbours (`share_empty`). The katakana twin uses ャ ュ ョ.

## Row keys (L23–L62)
あ か さ た な は ま や ら わ, each a five-element `replace` array of its row in vowel order a i u e o. や has an empty place for yi (no hiragana exists) and archaic ye 𛀁; わ has ゐ, archaic wu 𛄟, ゑ and を. ん is not part of this row.

## ヤ, punctuation, marks and ligature keys (L63–L78)
ヤ is the katakana ヤ row, with archaic yi and ye (𛄠 𛄡) in the places hiragana leaves empty; the katakana screen puts it at the や place. 、 carries 、。「」. The marks key 々 carries the iteration marks ゝ ゞ ヽ ヾ 々 〻 〆. The 合略 key ゟ carries the ligatures Unicode encodes: ゟ ヿ 〼 𪜈 𬼀 𬼂 𬻿.

## 拗音 row keys (L79–L106)
き し ち に ひ み り, each with the 拗音 array.

## Screen keys (L107–L158)
Keys that open screens. 拗音 and its 濁点, 半濁点 and katakana variants open the matching 拗音 screens. 濁点 (゛), 半濁点 (゜) and 小 open their screens for one letter (`after_one`), each with a katakana twin. かな toggles between hiragana and katakana.

## Function keys (L159–L174)
Backspace, space (long-press shows the layout list), enter, next layout and emoji.

## [screen.main] (L175–L177)
The ten rows, ん, っ and ー as direct keys (they are frequent), the punctuation, marks and ligature keys, the screen keys and the function keys.

## 拗音 screens (L178–L196)
The 拗音 screen is written by hand. 拗音濁 and 拗音半濁 are generated from it with the combining 濁点 or 半濁点 and `compose = true`, so only ぎ じ ぢ び (or ぴ) remain, each still with its ゃ ゅ ょ array. 拗音カナ maps the keys to katakana, drops the rest and gives them the katakana array; its 濁点 and 半濁点 screens are generated from it in turn.

## 濁点, 半濁点 and 小 (L197–L205)
濁点 and 半濁点 are generated from the main screen with the combining mark as suffix, `elements = true` and `compose = true`: only letters that compose into one character remain, in the keys' own texts and in their arrays (が … ぼ, ゔ on あ; ぱ … ぽ). Their `map` replaces the 拗音 key by the key opening the matching 拗音 screen. 小 maps letters to small kana, in keys and elements, and drops everything else: ぁ ぃ ぅ ぇ ぉ, ゕ ゖ, っ, ゃ ゅ ょ, ゎ and the small archaic ゐ ゑ を.

## カナ and its variants (L206–L216)
The katakana screen maps every hiragana letter to katakana, in keys and elements, places the ヤ key at や, and replaces each screen key by its katakana twin. Its 濁点 and 半濁点 screens are generated from it the same way as the hiragana ones (ヴ, ヷ ヸ ヹ ヺ appear by composition), and 小カナ maps to small katakana, with ヵ ヶ ヮ and the small archaic ヰ ヱ ヲ ン.
