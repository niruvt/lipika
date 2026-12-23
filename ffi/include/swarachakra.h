#ifndef SWARACHAKRA_H
#define SWARACHAKRA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define SC_OK 0
#define SC_ERROR 1
#define SC_NULL_ARGUMENT 2
#define SC_INVALID_ARGUMENT 3
#define SC_NO_ENGINE 4
#define SC_PANIC 5

#define SC_USER_DATA_KEY_BYTES 32

#define SC_EVENT_SET_GEOMETRY 0
#define SC_EVENT_SET_WHEEL 1
#define SC_EVENT_PICK_ELEMENT 2
#define SC_EVENT_TOUCH_DOWN 3
#define SC_EVENT_TOUCH_MOVE 4
#define SC_EVENT_TOUCH_UP 5
#define SC_EVENT_TOUCH_CANCEL 6
#define SC_EVENT_KEY_DOWN 7
#define SC_EVENT_KEY_UP 8
#define SC_EVENT_TIMER 9
#define SC_EVENT_CONTEXT 10
#define SC_EVENT_PICK_SUGGESTION 11
#define SC_EVENT_EMOJI_CATEGORY 12
#define SC_EVENT_PICK_EMOJI 13
#define SC_EVENT_EMOJI_SEARCH 14
#define SC_EVENT_CLOSE_EMOJI 15
#define SC_EVENT_SET_DAY 16
#define SC_EVENT_DISMISS 17
#define SC_EVENT_SELECT_LAYOUT 18
#define SC_EVENT_CONVERSION_FOCUS 19
#define SC_EVENT_CONVERSION_RESIZE 20

#define SC_PHYS_CODE 0
#define SC_PHYS_CHAR 1
#define SC_PHYS_ARROW 2
#define SC_PHYS_NUMPAD 3
#define SC_PHYS_ENTER 4
#define SC_PHYS_SPACE 5
#define SC_PHYS_ESCAPE 6
#define SC_PHYS_BACKSPACE 7
#define SC_PHYS_OTHER 8

#define SC_MOD_CTRL 1
#define SC_MOD_ALT 2
#define SC_MOD_SHIFT 4
#define SC_MOD_META 8

#define SC_ACTION_COMMIT 0
#define SC_ACTION_SET_COMPOSING 1
#define SC_ACTION_FINISH_COMPOSING 2
#define SC_ACTION_DELETE_BEFORE 3
#define SC_ACTION_PASS_THROUGH 4
#define SC_ACTION_STATE_CHANGED 5
#define SC_ACTION_REQUEST_TIMER 6
#define SC_ACTION_FEEDBACK 7
#define SC_ACTION_SAVE_USER_DATA 8
#define SC_ACTION_NEXT_LAYOUT 9
#define SC_ACTION_NEXT_INPUT_METHOD 10
#define SC_ACTION_HIDE 11
#define SC_ACTION_DELETE_SELECTION 12
#define SC_ACTION_SHOW_LAYOUTS 13

#define SC_COMPASS_NONE (-1)

typedef struct ScEngine ScEngine;

typedef struct {
    const uint8_t *ptr;
    size_t len;
} ScStr;

typedef struct {
    uint8_t *ptr;
    size_t len;
    size_t cap;
} ScBuffer;

typedef struct {
    float x;
    float y;
} ScPoint;

typedef struct {
    float x;
    float y;
    float width;
    float height;
} ScRect;

typedef struct {
    ScStr key;
    ScRect rect;
} ScKeyRect;

typedef struct {
    ScStr key;
    float start_angle;
} ScKeyAngle;

typedef struct {
    ScStr key;
    int32_t north;
    int32_t east;
    int32_t south;
    int32_t west;
} ScKeyCompass;

typedef struct {
    uint32_t kind;
    uint32_t id;
    uint64_t t;
    float x;
    float y;
    uint32_t index;
    uint32_t phys;
    uint32_t value;
    uint32_t mods;
    uint32_t purpose;
    uint8_t repeat;
    uint8_t no_learning;
    uint8_t has_selection;
    ScStr text;
    ScRect keyboard_rect;
    ScPoint optical_center;
    float chakra_radius_px;
    float start_angle;
    const ScKeyRect *keys;
    size_t keys_len;
    const ScKeyAngle *angles;
    size_t angles_len;
    const ScKeyCompass *compass;
    size_t compass_len;
    const ScStr *share_empty;
    size_t share_empty_len;
} ScEvent;

typedef struct {
    uint32_t kind;
    uint32_t feedback;
    uint64_t at;
    ScStr text;
} ScAction;

int32_t sc_engine_new(ScStr master, const ScStr *layouts, size_t layouts_len, ScStr settings,
                      ScEngine **out);
void sc_engine_free(ScEngine *engine);
int32_t sc_handle_event(ScEngine *engine, const ScEvent *event, const ScAction **actions,
                        size_t *actions_len);
int32_t sc_state(ScEngine *engine, ScStr *out);
int32_t sc_layout(ScEngine *engine, ScStr *out);
int32_t sc_layout_info(ScEngine *engine, ScStr *out);
int32_t sc_warnings(ScEngine *engine, ScStr *out);
int32_t sc_backspace_modes(ScEngine *engine, ScStr layout_id, ScStr *out);
int32_t sc_add_word_source(ScEngine *engine, ScStr layout_id, ScStr format, ScStr role,
                           ScStr data);
int32_t sc_add_conversion_source(ScEngine *engine, ScStr layout_id, ScStr data);
int32_t sc_add_emoji_list(ScEngine *engine, ScStr data);
int32_t sc_add_emoji_names(ScEngine *engine, ScStr locale, ScStr data);
int32_t sc_lexicon_complete(ScEngine *engine, ScStr layout_id, ScStr prefix, uint32_t limit,
                            ScStr *out);
int32_t sc_add_speech_source(ScEngine *engine, ScStr locale, ScStr data);
int32_t sc_spoken_name(ScEngine *engine, ScStr output, ScStr *out);
int32_t sc_spoken_key_name(ScEngine *engine, ScStr screen, ScStr key, ScStr *out);
int32_t sc_compile_lexicon(ScEngine *engine, ScBuffer *out);
int32_t sc_load_compiled_lexicon(ScEngine *engine, ScStr data);
int32_t sc_load_user_data(ScEngine *engine, ScStr blob, const uint8_t *key);
int32_t sc_export_user_data(ScEngine *engine, ScBuffer *out);
int32_t sc_wipe_user_data(ScEngine *engine);
int32_t sc_load_translations(ScEngine *engine, ScStr locale, ScStr data);
int32_t sc_message(ScEngine *engine, ScStr id, ScStr args_json, ScStr *out);
int32_t sc_unicode_version(uint32_t *major, uint32_t *minor, uint32_t *patch);
int32_t sc_toml_to_json(ScStr toml, ScBuffer *out);
int32_t sc_check_pack(ScStr manifest, ScStr signature, const ScStr *paths, const ScStr *contents,
                      size_t file_count, const uint8_t *keys, size_t key_count, ScBuffer *out);
void sc_free_buffer(ScBuffer buffer);
int32_t sc_last_error(ScEngine *engine, ScStr *out);

#ifdef __cplusplus
}
#endif

#endif
