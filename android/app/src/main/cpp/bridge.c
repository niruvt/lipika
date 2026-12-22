#include <jni.h>
#include <stdlib.h>
#include <string.h>

#include "swarachakra.h"

#define NATIVE(name) Java_io_github_niruvt_chakra_Native_##name

typedef struct {
    uint8_t *data;
    size_t len;
} Bytes;

typedef struct {
    uint8_t *data;
    size_t len;
    size_t cap;
} Out;

static Bytes take(JNIEnv *env, jbyteArray array) {
    Bytes b = {NULL, 0};
    if (array == NULL) {
        return b;
    }
    jsize n = (*env)->GetArrayLength(env, array);
    b.data = malloc(n > 0 ? (size_t)n : 1);
    b.len = (size_t)n;
    if (n > 0 && b.data != NULL) {
        (*env)->GetByteArrayRegion(env, array, 0, n, (jbyte *)b.data);
    }
    return b;
}

static ScStr view(Bytes b) {
    ScStr s = {b.data, b.len};
    return s;
}

static void put(Out *o, const void *data, size_t len) {
    if (o->len + len > o->cap) {
        size_t cap = o->cap == 0 ? 256 : o->cap;
        while (cap < o->len + len) {
            cap *= 2;
        }
        uint8_t *grown = realloc(o->data, cap);
        if (grown == NULL) {
            return;
        }
        o->data = grown;
        o->cap = cap;
    }
    memcpy(o->data + o->len, data, len);
    o->len += len;
}

static jbyteArray finish(JNIEnv *env, Out *o) {
    jbyteArray result = (*env)->NewByteArray(env, (jsize)o->len);
    if (result != NULL && o->len > 0) {
        (*env)->SetByteArrayRegion(env, result, 0, (jsize)o->len, (const jbyte *)o->data);
    }
    free(o->data);
    return result;
}

static jbyteArray with_status(JNIEnv *env, int32_t status, const uint8_t *data, size_t len) {
    Out o = {NULL, 0, 0};
    put(&o, &status, sizeof status);
    if (len > 0) {
        put(&o, data, len);
    }
    return finish(env, &o);
}

static ScEngine *engine_of(jlong handle) {
    return (ScEngine *)(intptr_t)handle;
}

JNIEXPORT jlongArray JNICALL NATIVE(newEngine)(JNIEnv *env, jclass cls, jbyteArray master,
                                               jobjectArray layouts, jbyteArray settings) {
    (void)cls;
    jsize count = layouts == NULL ? 0 : (*env)->GetArrayLength(env, layouts);
    Bytes *files = calloc(count > 0 ? (size_t)count : 1, sizeof(Bytes));
    ScStr *views = calloc(count > 0 ? (size_t)count : 1, sizeof(ScStr));
    for (jsize i = 0; i < count; i++) {
        jbyteArray item = (jbyteArray)(*env)->GetObjectArrayElement(env, layouts, i);
        files[i] = take(env, item);
        views[i] = view(files[i]);
        (*env)->DeleteLocalRef(env, item);
    }
    Bytes m = take(env, master);
    Bytes s = take(env, settings);
    ScEngine *engine = NULL;
    int32_t status = sc_engine_new(view(m), views, (size_t)count, view(s), &engine);
    for (jsize i = 0; i < count; i++) {
        free(files[i].data);
    }
    free(files);
    free(views);
    free(m.data);
    free(s.data);
    jlong values[2] = {(jlong)(intptr_t)engine, (jlong)status};
    jlongArray result = (*env)->NewLongArray(env, 2);
    if (result != NULL) {
        (*env)->SetLongArrayRegion(env, result, 0, 2, values);
    }
    return result;
}

JNIEXPORT void JNICALL NATIVE(free)(JNIEnv *env, jclass cls, jlong handle) {
    (void)env;
    (void)cls;
    sc_engine_free(engine_of(handle));
}

static ScStr *names(JNIEnv *env, jobjectArray ids, Bytes **storage, jsize *count) {
    *count = ids == NULL ? 0 : (*env)->GetArrayLength(env, ids);
    *storage = calloc(*count > 0 ? (size_t)*count : 1, sizeof(Bytes));
    ScStr *out = calloc(*count > 0 ? (size_t)*count : 1, sizeof(ScStr));
    for (jsize i = 0; i < *count; i++) {
        jbyteArray item = (jbyteArray)(*env)->GetObjectArrayElement(env, ids, i);
        (*storage)[i] = take(env, item);
        out[i] = view((*storage)[i]);
        (*env)->DeleteLocalRef(env, item);
    }
    return out;
}

static void release(Bytes *storage, jsize count) {
    for (jsize i = 0; i < count; i++) {
        free(storage[i].data);
    }
    free(storage);
}

JNIEXPORT jbyteArray JNICALL NATIVE(event)(JNIEnv *env, jclass cls, jlong handle, jintArray ints,
                                           jfloatArray floats, jlong t, jbyteArray text,
                                           jobjectArray key_ids, jfloatArray key_rects,
                                           jobjectArray angle_ids, jfloatArray angles) {
    (void)cls;
    jint i[10] = {0};
    jfloat f[10] = {0};
    jsize int_count = (*env)->GetArrayLength(env, ints);
    (*env)->GetIntArrayRegion(env, ints, 0, int_count < 10 ? int_count : 10, i);
    (*env)->GetFloatArrayRegion(env, floats, 0, 10, f);
    ScEvent e;
    memset(&e, 0, sizeof e);
    e.kind = (uint32_t)i[0];
    e.id = (uint32_t)i[1];
    e.index = (uint32_t)i[2];
    e.phys = (uint32_t)i[3];
    e.value = (uint32_t)i[4];
    e.mods = (uint32_t)i[5];
    e.purpose = (uint32_t)i[6];
    e.repeat = (uint8_t)i[7];
    e.no_learning = (uint8_t)i[8];
    e.has_selection = (uint8_t)i[9];
    e.t = (uint64_t)t;
    e.x = f[0];
    e.y = f[1];
    e.keyboard_rect = (ScRect){f[2], f[3], f[4], f[5]};
    e.optical_center = (ScPoint){f[6], f[7]};
    e.chakra_radius_px = f[8];
    e.start_angle = f[9];
    Bytes body = take(env, text);
    e.text = view(body);

    Bytes *key_storage = NULL;
    jsize key_count = 0;
    ScStr *key_names = names(env, key_ids, &key_storage, &key_count);
    ScKeyRect *rects = calloc(key_count > 0 ? (size_t)key_count : 1, sizeof(ScKeyRect));
    if (key_count > 0 && key_rects != NULL) {
        jfloat *r = calloc((size_t)key_count * 4, sizeof(jfloat));
        (*env)->GetFloatArrayRegion(env, key_rects, 0, key_count * 4, r);
        for (jsize k = 0; k < key_count; k++) {
            rects[k].key = key_names[k];
            rects[k].rect = (ScRect){r[4 * k], r[4 * k + 1], r[4 * k + 2], r[4 * k + 3]};
        }
        free(r);
    }
    e.keys = rects;
    e.keys_len = (size_t)key_count;
    if (e.kind == SC_EVENT_SET_WHEEL) {
        e.share_empty = key_names;
        e.share_empty_len = (size_t)key_count;
    }

    Bytes *angle_storage = NULL;
    jsize angle_count = 0;
    ScStr *angle_names = names(env, angle_ids, &angle_storage, &angle_count);
    ScKeyAngle *per_key = calloc(angle_count > 0 ? (size_t)angle_count : 1, sizeof(ScKeyAngle));
    if (angle_count > 0) {
        jfloat *a = calloc((size_t)angle_count, sizeof(jfloat));
        (*env)->GetFloatArrayRegion(env, angles, 0, angle_count, a);
        for (jsize k = 0; k < angle_count; k++) {
            per_key[k].key = angle_names[k];
            per_key[k].start_angle = a[k];
        }
        free(a);
    }
    e.angles = per_key;
    e.angles_len = (size_t)angle_count;

    const ScAction *actions = NULL;
    size_t count = 0;
    int32_t status = sc_handle_event(engine_of(handle), &e, &actions, &count);

    Out o = {NULL, 0, 0};
    put(&o, &status, sizeof status);
    uint32_t n = status == SC_OK ? (uint32_t)count : 0;
    put(&o, &n, sizeof n);
    for (uint32_t k = 0; k < n; k++) {
        uint32_t len = (uint32_t)actions[k].text.len;
        int64_t at = (int64_t)actions[k].at;
        put(&o, &actions[k].kind, sizeof(uint32_t));
        put(&o, &actions[k].feedback, sizeof(uint32_t));
        put(&o, &at, sizeof at);
        put(&o, &len, sizeof len);
        if (len > 0) {
            put(&o, actions[k].text.ptr, len);
        }
    }
    free(body.data);
    release(key_storage, key_count);
    free(key_names);
    free(rects);
    release(angle_storage, angle_count);
    free(angle_names);
    free(per_key);
    return finish(env, &o);
}

JNIEXPORT jbyteArray JNICALL NATIVE(query)(JNIEnv *env, jclass cls, jlong handle, jint which,
                                           jbyteArray first, jbyteArray second) {
    (void)cls;
    ScEngine *engine = engine_of(handle);
    Bytes a = take(env, first);
    Bytes b = take(env, second);
    ScStr out = {NULL, 0};
    int32_t status;
    switch (which) {
    case 0:
        status = sc_state(engine, &out);
        break;
    case 1:
        status = sc_layout(engine, &out);
        break;
    case 2:
        status = sc_warnings(engine, &out);
        break;
    case 3:
        status = sc_last_error(engine, &out);
        break;
    case 4:
        status = sc_backspace_modes(engine, view(a), &out);
        break;
    case 5:
        status = sc_spoken_name(engine, view(a), &out);
        break;
    case 6:
        status = sc_spoken_key_name(engine, view(a), view(b), &out);
        break;
    case 7:
        status = sc_layout_info(engine, &out);
        break;
    default:
        status = SC_INVALID_ARGUMENT;
        break;
    }
    free(a.data);
    free(b.data);
    return with_status(env, status, out.ptr, status == SC_OK ? out.len : 0);
}

JNIEXPORT jint JNICALL NATIVE(load)(JNIEnv *env, jclass cls, jlong handle, jint which,
                                    jbyteArray first, jbyteArray second) {
    (void)cls;
    ScEngine *engine = engine_of(handle);
    Bytes a = take(env, first);
    Bytes b = take(env, second);
    int32_t status;
    switch (which) {
    case 0:
        status = sc_load_translations(engine, view(a), view(b));
        break;
    case 1:
        status = sc_add_speech_source(engine, view(a), view(b));
        break;
    case 2:
        status = sc_load_compiled_lexicon(engine, view(a));
        break;
    case 3:
        status = sc_add_conversion_source(engine, view(a), view(b));
        break;
    case 4:
        status = sc_add_emoji_list(engine, view(a));
        break;
    case 5:
        status = sc_add_emoji_names(engine, view(a), view(b));
        break;
    case 6:
        status = b.len == SC_USER_DATA_KEY_BYTES ? sc_load_user_data(engine, view(a), b.data)
                                                 : SC_INVALID_ARGUMENT;
        if (b.data != NULL) {
            memset(b.data, 0, b.len);
        }
        break;
    case 7:
        status = sc_wipe_user_data(engine);
        break;
    default:
        status = SC_INVALID_ARGUMENT;
        break;
    }
    free(a.data);
    free(b.data);
    return status;
}

JNIEXPORT jint JNICALL NATIVE(addWordSource)(JNIEnv *env, jclass cls, jlong handle,
                                             jbyteArray layout, jbyteArray format,
                                             jbyteArray role, jbyteArray data) {
    (void)cls;
    Bytes l = take(env, layout);
    Bytes f = take(env, format);
    Bytes r = take(env, role);
    Bytes d = take(env, data);
    int32_t status = sc_add_word_source(engine_of(handle), view(l), view(f), view(r), view(d));
    free(l.data);
    free(f.data);
    free(r.data);
    free(d.data);
    return status;
}

JNIEXPORT jbyteArray JNICALL NATIVE(compileLexicon)(JNIEnv *env, jclass cls, jlong handle) {
    (void)cls;
    ScBuffer buffer = {NULL, 0, 0};
    int32_t status = sc_compile_lexicon(engine_of(handle), &buffer);
    jbyteArray result = with_status(env, status, buffer.ptr, status == SC_OK ? buffer.len : 0);
    sc_free_buffer(buffer);
    return result;
}

JNIEXPORT jbyteArray JNICALL NATIVE(tomlToJson)(JNIEnv *env, jclass cls, jbyteArray toml) {
    (void)cls;
    Bytes t = take(env, toml);
    ScBuffer buffer = {NULL, 0, 0};
    int32_t status = sc_toml_to_json(view(t), &buffer);
    free(t.data);
    jbyteArray result = with_status(env, status, buffer.ptr, buffer.len);
    sc_free_buffer(buffer);
    return result;
}

JNIEXPORT jbyteArray JNICALL NATIVE(checkPack)(JNIEnv *env, jclass cls, jbyteArray manifest,
                                               jbyteArray signature, jobjectArray paths,
                                               jobjectArray contents, jbyteArray keys) {
    (void)cls;
    Bytes *path_storage = NULL;
    Bytes *content_storage = NULL;
    jsize path_count = 0;
    jsize content_count = 0;
    ScStr *path_views = names(env, paths, &path_storage, &path_count);
    ScStr *content_views = names(env, contents, &content_storage, &content_count);
    Bytes m = take(env, manifest);
    Bytes s = take(env, signature);
    Bytes k = take(env, keys);
    ScBuffer buffer = {NULL, 0, 0};
    size_t count = (size_t)(path_count < content_count ? path_count : content_count);
    int32_t status = sc_check_pack(view(m), view(s), path_views, content_views, count,
                                   k.data, k.len / 32, &buffer);
    jbyteArray result = with_status(env, status, buffer.ptr, buffer.len);
    sc_free_buffer(buffer);
    free(m.data);
    free(s.data);
    free(k.data);
    release(path_storage, path_count);
    release(content_storage, content_count);
    free(path_views);
    free(content_views);
    return result;
}

JNIEXPORT jintArray JNICALL NATIVE(unicodeVersion)(JNIEnv *env, jclass cls) {
    (void)cls;
    uint32_t major = 0, minor = 0, patch = 0;
    sc_unicode_version(&major, &minor, &patch);
    jint values[3] = {(jint)major, (jint)minor, (jint)patch};
    jintArray result = (*env)->NewIntArray(env, 3);
    if (result != NULL) {
        (*env)->SetIntArrayRegion(env, result, 0, 3, values);
    }
    return result;
}
