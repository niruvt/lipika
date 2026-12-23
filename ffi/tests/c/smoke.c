#include <stdio.h>
#include <string.h>

#include "lipika.h"

static LpStr str(const char *s) {
    LpStr out = {(const uint8_t *)s, strlen(s)};
    return out;
}

static int fail(const char *what) {
    fprintf(stderr, "smoke: %s\n", what);
    return 1;
}

static int tap(LpEngine *engine, uint32_t kind, uint64_t t, const LpAction **actions,
               size_t *count) {
    LpEvent event;
    memset(&event, 0, sizeof event);
    event.kind = kind;
    event.id = 1;
    event.x = 50.0f;
    event.y = 50.0f;
    event.t = t;
    return lp_handle_event(engine, &event, actions, count);
}

int main(void) {
    uint32_t major = 0, minor = 0, patch = 0;
    if (lp_unicode_version(&major, &minor, &patch) != LP_OK || major < 15) {
        return fail("unicode version");
    }
    LpStr master = str("format_version = 1\nlayouts = [\"x.toml\"]\n");
    LpStr layout = str("format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\n"
                       "script = \"Latn\"\n[key.bksp]\naction = \"backspace\"\n"
                       "[screen.main]\nkeys = [\"a\", \"@bksp\"]\n");
    LpStr settings = str("format_version = 1\n");
    LpEngine *bad = NULL;
    if (lp_engine_new(master, &layout, 1, str("nonsense"), &bad) != LP_ERROR || bad == NULL) {
        return fail("bad settings accepted");
    }
    LpStr error = {0};
    if (lp_last_error(bad, &error) != LP_OK || error.len == 0) {
        return fail("no error text");
    }
    if (lp_state(bad, &error) != LP_NO_ENGINE) {
        return fail("failed engine answered");
    }
    lp_engine_free(bad);

    LpEngine *engine = NULL;
    if (lp_engine_new(master, &layout, 1, settings, &engine) != LP_OK) {
        return fail("engine");
    }
    LpKeyRect keys[2] = {
        {str("a"), {0.0f, 0.0f, 100.0f, 100.0f}},
        {str("bksp"), {100.0f, 0.0f, 100.0f, 100.0f}},
    };
    LpEvent geometry;
    memset(&geometry, 0, sizeof geometry);
    geometry.kind = LP_EVENT_SET_GEOMETRY;
    geometry.text = str("main");
    geometry.keyboard_rect = (LpRect){0.0f, 0.0f, 200.0f, 100.0f};
    geometry.optical_center = (LpPoint){100.0f, 50.0f};
    geometry.chakra_radius_px = 80.0f;
    geometry.keys = keys;
    geometry.keys_len = 2;
    const LpAction *actions = NULL;
    size_t count = 0;
    if (lp_handle_event(engine, &geometry, &actions, &count) != LP_OK) {
        return fail("geometry");
    }
    if (tap(engine, LP_EVENT_TOUCH_DOWN, 0, &actions, &count) != LP_OK ||
        tap(engine, LP_EVENT_TOUCH_UP, 10, &actions, &count) != LP_OK) {
        return fail("tap");
    }
    int committed = 0;
    for (size_t i = 0; i < count; i++) {
        if (actions[i].kind == LP_ACTION_COMMIT && actions[i].text.len == 1 &&
            actions[i].text.ptr[0] == 'a') {
            committed = 1;
        }
    }
    if (!committed) {
        return fail("tap did not commit a");
    }
    LpStr state = {0};
    if (lp_state(engine, &state) != LP_OK || state.len == 0 || state.ptr[0] != '{') {
        return fail("state");
    }
    LpBuffer cache = {0};
    if (lp_compile_lexicon(engine, &cache) != LP_OK || cache.len == 0) {
        return fail("compile lexicon");
    }
    lp_free_buffer(cache);
    lp_engine_free(engine);
    puts("smoke: ok");
    return 0;
}
