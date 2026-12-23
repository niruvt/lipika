#ifndef LIPIKA_H
#define LIPIKA_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define LP_OK 0
#define LP_ERROR 1
#define LP_NULL_ARGUMENT 2
#define LP_INVALID_ARGUMENT 3
#define LP_NO_ENGINE 4
#define LP_PANIC 5

#define LP_USER_DATA_KEY_BYTES 32

#define LP_EVENT_SET_GEOMETRY 0
#define LP_EVENT_SET_WHEEL 1
#define LP_EVENT_PICK_ELEMENT 2
#define LP_EVENT_TOUCH_DOWN 3
#define LP_EVENT_TOUCH_MOVE 4
#define LP_EVENT_TOUCH_UP 5
#define LP_EVENT_TOUCH_CANCEL 6
#define LP_EVENT_KEY_DOWN 7
#define LP_EVENT_KEY_UP 8
#define LP_EVENT_TIMER 9
#define LP_EVENT_CONTEXT 10
#define LP_EVENT_PICK_SUGGESTION 11
#define LP_EVENT_EMOJI_CATEGORY 12
#define LP_EVENT_PICK_EMOJI 13
#define LP_EVENT_EMOJI_SEARCH 14
#define LP_EVENT_CLOSE_EMOJI 15
#define LP_EVENT_SET_DAY 16
#define LP_EVENT_DISMISS 17
#define LP_EVENT_SELECT_LAYOUT 18
#define LP_EVENT_CONVERSION_FOCUS 19
#define LP_EVENT_CONVERSION_RESIZE 20

#define LP_PHYS_CODE 0
#define LP_PHYS_CHAR 1
#define LP_PHYS_ARROW 2
#define LP_PHYS_NUMPAD 3
#define LP_PHYS_ENTER 4
#define LP_PHYS_SPACE 5
#define LP_PHYS_ESCAPE 6
#define LP_PHYS_BACKSPACE 7
#define LP_PHYS_OTHER 8

#define LP_MOD_CTRL 1
#define LP_MOD_ALT 2
#define LP_MOD_SHIFT 4
#define LP_MOD_META 8

#define LP_ACTION_COMMIT 0
#define LP_ACTION_SET_COMPOSING 1
#define LP_ACTION_FINISH_COMPOSING 2
#define LP_ACTION_DELETE_BEFORE 3
#define LP_ACTION_PASS_THROUGH 4
#define LP_ACTION_STATE_CHANGED 5
#define LP_ACTION_REQUEST_TIMER 6
#define LP_ACTION_FEEDBACK 7
#define LP_ACTION_SAVE_USER_DATA 8
#define LP_ACTION_NEXT_LAYOUT 9
#define LP_ACTION_NEXT_INPUT_METHOD 10
#define LP_ACTION_HIDE 11
#define LP_ACTION_DELETE_SELECTION 12
#define LP_ACTION_SHOW_LAYOUTS 13

#define LP_COMPASS_NONE (-1)

typedef struct LpEngine LpEngine;

typedef struct {
    const uint8_t *ptr;
    size_t len;
} LpStr;

typedef struct {
    uint8_t *ptr;
    size_t len;
    size_t cap;
} LpBuffer;

typedef struct {
    float x;
    float y;
} LpPoint;

typedef struct {
    float x;
    float y;
    float width;
    float height;
} LpRect;

typedef struct {
    LpStr key;
    LpRect rect;
} LpKeyRect;

typedef struct {
    LpStr key;
    float start_angle;
} LpKeyAngle;

typedef struct {
    LpStr key;
    int32_t north;
    int32_t east;
    int32_t south;
    int32_t west;
} LpKeyCompass;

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
    LpStr text;
    LpRect keyboard_rect;
    LpPoint optical_center;
    float chakra_radius_px;
    float start_angle;
    const LpKeyRect *keys;
    size_t keys_len;
    const LpKeyAngle *angles;
    size_t angles_len;
    const LpKeyCompass *compass;
    size_t compass_len;
    const LpStr *share_empty;
    size_t share_empty_len;
} LpEvent;

typedef struct {
    uint32_t kind;
    uint32_t feedback;
    uint64_t at;
    LpStr text;
} LpAction;

int32_t lp_engine_new(LpStr master, const LpStr *layouts, size_t layouts_len, LpStr settings,
                      LpEngine **out);
void lp_engine_free(LpEngine *engine);
int32_t lp_handle_event(LpEngine *engine, const LpEvent *event, const LpAction **actions,
                        size_t *actions_len);
int32_t lp_state(LpEngine *engine, LpStr *out);
int32_t lp_layout(LpEngine *engine, LpStr *out);
int32_t lp_layout_info(LpEngine *engine, LpStr *out);
int32_t lp_warnings(LpEngine *engine, LpStr *out);
int32_t lp_backspace_modes(LpEngine *engine, LpStr layout_id, LpStr *out);
int32_t lp_add_word_source(LpEngine *engine, LpStr layout_id, LpStr format, LpStr role,
                           LpStr data);
int32_t lp_add_conversion_source(LpEngine *engine, LpStr layout_id, LpStr data);
int32_t lp_add_emoji_list(LpEngine *engine, LpStr data);
int32_t lp_add_emoji_names(LpEngine *engine, LpStr locale, LpStr data);
int32_t lp_lexicon_complete(LpEngine *engine, LpStr layout_id, LpStr prefix, uint32_t limit,
                            LpStr *out);
int32_t lp_add_speech_source(LpEngine *engine, LpStr locale, LpStr data);
int32_t lp_spoken_name(LpEngine *engine, LpStr output, LpStr *out);
int32_t lp_spoken_key_name(LpEngine *engine, LpStr screen, LpStr key, LpStr *out);
int32_t lp_compile_lexicon(LpEngine *engine, LpBuffer *out);
int32_t lp_load_compiled_lexicon(LpEngine *engine, LpStr data);
int32_t lp_load_user_data(LpEngine *engine, LpStr blob, const uint8_t *key);
int32_t lp_export_user_data(LpEngine *engine, LpBuffer *out);
int32_t lp_wipe_user_data(LpEngine *engine);
int32_t lp_load_translations(LpEngine *engine, LpStr locale, LpStr data);
int32_t lp_message(LpEngine *engine, LpStr id, LpStr args_json, LpStr *out);
int32_t lp_unicode_version(uint32_t *major, uint32_t *minor, uint32_t *patch);
int32_t lp_toml_to_json(LpStr toml, LpBuffer *out);
int32_t lp_check_pack(LpStr manifest, LpStr signature, const LpStr *paths, const LpStr *contents,
                      size_t file_count, const uint8_t *keys, size_t key_count, LpBuffer *out);
void lp_free_buffer(LpBuffer buffer);
int32_t lp_last_error(LpEngine *engine, LpStr *out);

#ifdef __cplusplus
}
#endif

#endif
