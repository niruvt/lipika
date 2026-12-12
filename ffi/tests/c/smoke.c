#include <stdio.h>
#include <string.h>

#include "swarachakra.h"

static ScStr str(const char *s) {
    ScStr out = {(const uint8_t *)s, strlen(s)};
    return out;
}

static int fail(const char *what) {
    fprintf(stderr, "smoke: %s\n", what);
    return 1;
}

static int tap(ScEngine *engine, uint32_t kind, uint64_t t, const ScAction **actions,
               size_t *count) {
    ScEvent event;
    memset(&event, 0, sizeof event);
    event.kind = kind;
    event.id = 1;
    event.x = 50.0f;
    event.y = 50.0f;
    event.t = t;
    return sc_handle_event(engine, &event, actions, count);
}

int main(void) {
    uint32_t major = 0, minor = 0, patch = 0;
    if (sc_unicode_version(&major, &minor, &patch) != SC_OK || major < 15) {
        return fail("unicode version");
    }
    ScStr master = str("format_version = 1\nlayouts = [\"x.toml\"]\n");
    ScStr layout = str("format_version = 1\n[layout]\nid = \"x\"\nname = \"X\"\n"
                       "script = \"Latn\"\n[key.bksp]\naction = \"backspace\"\n"
                       "[screen.main]\nkeys = [\"a\", \"@bksp\"]\n");
    ScStr settings = str("format_version = 1\n");
    ScEngine *bad = NULL;
    if (sc_engine_new(master, &layout, 1, str("nonsense"), &bad) != SC_ERROR || bad == NULL) {
        return fail("bad settings accepted");
    }
    ScStr error = {0};
    if (sc_last_error(bad, &error) != SC_OK || error.len == 0) {
        return fail("no error text");
    }
    if (sc_state(bad, &error) != SC_NO_ENGINE) {
        return fail("failed engine answered");
    }
    sc_engine_free(bad);

    ScEngine *engine = NULL;
    if (sc_engine_new(master, &layout, 1, settings, &engine) != SC_OK) {
        return fail("engine");
    }
    ScKeyRect keys[2] = {
        {str("a"), {0.0f, 0.0f, 100.0f, 100.0f}},
        {str("bksp"), {100.0f, 0.0f, 100.0f, 100.0f}},
    };
    ScEvent geometry;
    memset(&geometry, 0, sizeof geometry);
    geometry.kind = SC_EVENT_SET_GEOMETRY;
    geometry.text = str("main");
    geometry.keyboard_rect = (ScRect){0.0f, 0.0f, 200.0f, 100.0f};
    geometry.optical_center = (ScPoint){100.0f, 50.0f};
    geometry.chakra_radius_px = 80.0f;
    geometry.keys = keys;
    geometry.keys_len = 2;
    const ScAction *actions = NULL;
    size_t count = 0;
    if (sc_handle_event(engine, &geometry, &actions, &count) != SC_OK) {
        return fail("geometry");
    }
    if (tap(engine, SC_EVENT_TOUCH_DOWN, 0, &actions, &count) != SC_OK ||
        tap(engine, SC_EVENT_TOUCH_UP, 10, &actions, &count) != SC_OK) {
        return fail("tap");
    }
    int committed = 0;
    for (size_t i = 0; i < count; i++) {
        if (actions[i].kind == SC_ACTION_COMMIT && actions[i].text.len == 1 &&
            actions[i].text.ptr[0] == 'a') {
            committed = 1;
        }
    }
    if (!committed) {
        return fail("tap did not commit a");
    }
    ScStr state = {0};
    if (sc_state(engine, &state) != SC_OK || state.len == 0 || state.ptr[0] != '{') {
        return fail("state");
    }
    ScBuffer cache = {0};
    if (sc_compile_lexicon(engine, &cache) != SC_OK || cache.len == 0) {
        return fail("compile lexicon");
    }
    sc_free_buffer(cache);
    sc_engine_free(engine);
    puts("smoke: ok");
    return 0;
}
