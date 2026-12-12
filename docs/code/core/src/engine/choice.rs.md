# core/src/engine/choice.rs

The choice on backspace in grapheme mode (spec §6.3). When a single, unhurried backspace tap lands on a conjunct cluster such as ष्ट्या, nothing is deleted at once; after a short wait the engine offers how much of the cluster to delete. Times are event times: the core has no clock, it asks for a timer.

## Choice and ChoiceOption (L3–L15)
An open list remembers the text before the cursor it was made for, the cluster and its options. Each option has the text shown (the current word as it would remain), the text to delete and the part of the cluster that is kept.

## backspace_tap (L18–L60)
Every backspace tap (not a repeat) comes here. With a selection, in any mode but grapheme, while a reading or an emoji search is typed, the ordinary deletion applies and nothing is put off. While a list is open, the tap deletes the whole cluster and closes the list. Otherwise the tap's time decides: within `backspace_quick_ms` of the previous tap it belongs to a quick series and deletes one unit (a code point with any invisible characters after it); if the first tap of the series had been put off, it is deleted together with this one. A first tap on a conjunct cluster that is not a standard conjunct is put off, and a timer is asked for at the end of the window. Any other first tap deletes the whole cluster at once.

## backspace_held and backspace_released (L62–L77)
When key repeat starts, a put-off tap and the series are forgotten: the repeats delete whole clusters, and no list opens from a hold. When the key is let go with a tap still put off, the timer is asked for again, so the list opens once the window has passed.

## open_due_choice (L79–L91)
On a timer, a put-off tap whose window has passed opens the list, unless the backspace key (on screen or physical) is still held.

## build_choice (L93–L124)
Makes the options for the last cluster. The cluster is cut into units (`text::choice_units`, so a standard conjunct is one unit). Option *k* keeps the first *k* units: from the whole cluster gone to only its last unit gone. Each is shown as the current word (from the last space) as it would remain; an option that would show nothing is left out, which is why क्ष्म offers only क्ष and क्ष्.

## open_choice, choice_candidates, pick_choice, dismiss (L126–L162)
A list is open only while the text before the cursor is still what it was made for, so any change of the text (typing, a context from the app) closes it without changing anything. Its options are offered as suggestions of kind `DeleteChoice`. Picking one deletes the chosen tail and remembers the kept part for the preview. `Dismiss` closes the list (and forgets a put-off tap) without deleting.
