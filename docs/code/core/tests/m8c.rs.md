# core/tests/m8c.rs

Acceptance test 59 of milestone 8c (spec §3.1f): the emoji screen.

## Constants and helpers (L1–L93)
Master files with the emoji switch on (default) and off; settings with Marathi as UI language, with learning on, and with the emoji setting off and on. A layout with g, r, ह, स, an emoji key, backspace and enter. A tiny emoji list in Unicode's format (two categories, a fully-qualified and an unqualified smiling face, a waving hand with a skin-tone variant, and a component that must be ignored) and Marathi names. `engine` loads it all and places the keys in a row; `tap`, `texts` and `commits` press keys and read the results.

## the_emoji_key_opens_categories_from_the_data (L95–L117)
The emoji key opens the screen. The categories and their order come from the data (the component group is left out); only the fully-qualified smiling face is listed; names come in Marathi. The second category shows the waving hand with its skin-tone variant. An unknown category does nothing. Picking a variant commits it; closing the screen ends it.

## search_takes_the_keys_instead_of_the_app (L119–L138)
While searching, typed keys build the query and nothing reaches the app. "gr" finds the grinning face by its English name, backspace empties the query, "हस" finds it by its Marathi name. Enter ends the search, after which keys type into the app again.

## recents_need_learning (L140–L158)
Without learning, picked emojis are not remembered. With learning on, they are, most recent first and without repeats.

## the_switch_comes_from_master_and_settings (L160–L172)
The user setting overrides the master file in both directions; with the screen disabled the state says so and the emoji key does nothing.

## bad_emoji_data_is_rejected (L174–L183)
A list line without its fields and a name line without a tab are rejected with their own messages.
