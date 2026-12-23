package io.github.niruvt.chakra

import android.graphics.RectF

import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.json.JSONArray
import org.json.JSONObject

object Status {
    const val OK = 0
}

object EventKind {
    const val SET_GEOMETRY = 0
    const val SET_WHEEL = 1
    const val PICK_ELEMENT = 2
    const val TOUCH_DOWN = 3
    const val TOUCH_MOVE = 4
    const val TOUCH_UP = 5
    const val TOUCH_CANCEL = 6
    const val TIMER = 9
    const val CONTEXT = 10
    const val PICK_SUGGESTION = 11
    const val KEY_DOWN = 7
    const val KEY_UP = 8
    const val EMOJI_CATEGORY = 12
    const val PICK_EMOJI = 13
    const val EMOJI_SEARCH = 14
    const val CLOSE_EMOJI = 15
    const val PHYS_BACKSPACE = 7
    const val SET_DAY = 16
    const val DISMISS = 17
    const val SELECT_LAYOUT = 18
    const val CONVERSION_FOCUS = 19
    const val CONVERSION_RESIZE = 20
}

object ActionKind {
    const val COMMIT = 0
    const val SET_COMPOSING = 1
    const val FINISH_COMPOSING = 2
    const val DELETE_BEFORE = 3
    const val PASS_THROUGH = 4
    const val STATE_CHANGED = 5
    const val REQUEST_TIMER = 6
    const val FEEDBACK = 7
    const val SAVE_USER_DATA = 8
    const val NEXT_LAYOUT = 9
    const val NEXT_INPUT_METHOD = 10
    const val HIDE = 11
    const val DELETE_SELECTION = 12
    const val SHOW_LAYOUTS = 13
}

object FieldPurpose {
    const val NORMAL = 0
    const val PASSWORD = 1
    const val NUMBER = 2
    const val PHONE = 3
    const val EMAIL = 4
    const val URL = 5
}

class CoreException(val status: Int, val errors: String) : Exception(errors)

class Action(val kind: Int, val feedback: Int, val at: Long, val bytes: ByteArray) {
    val text: String get() = String(bytes, Charsets.UTF_8)
}

class KeyPlace(val id: String, val left: Float, val top: Float, val width: Float, val height: Float)

class Engine private constructor(private var handle: Long) : AutoCloseable {

    fun state(): JSONObject = JSONObject(checked(Native.query(handle, 0, null, null)))

    fun layout(): JSONObject = JSONObject(checked(Native.query(handle, 1, null, null)))

    fun layoutInfo(): JSONArray = JSONArray(checked(Native.query(handle, 7, null, null)))

    fun warnings(): JSONArray = JSONArray(checked(Native.query(handle, 2, null, null)))

    fun lastError(): String = body(Native.query(handle, 3, null, null))

    fun spokenKeyName(screen: String, key: String): String =
        checked(Native.query(handle, 6, utf8(screen), utf8(key)))

    fun loadTranslations(locale: String, data: ByteArray): Int =
        Native.load(handle, 0, utf8(locale), data)

    fun addSpeechSource(locale: String, data: ByteArray): Int =
        Native.load(handle, 1, utf8(locale), data)

    fun addConversionSource(layout: String, data: ByteArray): Int =
        Native.load(handle, 3, utf8(layout), data)

    fun loadCompiledLexicon(data: ByteArray): Int = Native.load(handle, 2, data, null)

    fun compileLexicon(): ByteArray? {
        val raw = Native.compileLexicon(handle)
        val status = ByteBuffer.wrap(raw).order(ByteOrder.nativeOrder()).int
        return if (status == Status.OK) raw.copyOfRange(4, raw.size) else null
    }

    fun addEmojiList(data: ByteArray): Int = Native.load(handle, 4, data, null)

    fun addEmojiNames(locale: String, data: ByteArray): Int = Native.load(handle, 5, utf8(locale), data)

    fun emojiCategory(index: Int): List<Action> =
        send(intArrayOf(EventKind.EMOJI_CATEGORY, 0, index, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L)

    fun pickEmoji(text: String, t: Long): List<Action> =
        send(intArrayOf(EventKind.PICK_EMOJI, 0, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), t, utf8(text))

    fun emojiSearch(active: Boolean): List<Action> =
        send(intArrayOf(EventKind.EMOJI_SEARCH, 0, if (active) 1 else 0, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L)

    fun selectLayout(id: String): List<Action> =
        send(intArrayOf(EventKind.SELECT_LAYOUT, 0, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L, utf8(id))

    fun dismiss(t: Long): List<Action> =
        send(intArrayOf(EventKind.DISMISS, 0, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), t)

    fun closeEmoji(): List<Action> =
        send(intArrayOf(EventKind.CLOSE_EMOJI, 0, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L)

    fun backspace(t: Long): List<Action> {
        val down = intArrayOf(EventKind.KEY_DOWN, 0, 0, EventKind.PHYS_BACKSPACE, 0, 0, 0, 0, 0)
        val up = intArrayOf(EventKind.KEY_UP, 0, 0, EventKind.PHYS_BACKSPACE, 0, 0, 0, 0, 0)
        return send(down, FloatArray(10), t) + send(up, FloatArray(10), t)
    }

    fun loadUserData(blob: ByteArray, key: ByteArray): Int = Native.load(handle, 6, blob, key)

    fun wipeUserData(): Int = Native.load(handle, 7, null, null)

    fun setDay(day: Int): List<Action> =
        send(intArrayOf(EventKind.SET_DAY, 0, 0, 0, day, 0, 0, 0, 0), FloatArray(10), 0L)

    fun addWordSource(layout: String, format: String, role: String, data: ByteArray): Int =
        Native.addWordSource(handle, utf8(layout), utf8(format), utf8(role), data)

    fun touch(kind: Int, id: Int, x: Float, y: Float, t: Long): List<Action> =
        send(intArrayOf(kind, id, 0, 0, 0, 0, 0, 0, 0), floatArrayOf(x, y, 0f, 0f, 0f, 0f, 0f, 0f, 0f, 0f), t)

    fun cancel(id: Int, t: Long): List<Action> =
        send(intArrayOf(EventKind.TOUCH_CANCEL, id, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), t)

    fun timer(t: Long): List<Action> = send(intArrayOf(EventKind.TIMER, 0, 0, 0, 0, 0, 0, 0, 0), FloatArray(10), t)

    fun pickElement(key: String, index: Int, t: Long): List<Action> =
        send(intArrayOf(EventKind.PICK_ELEMENT, 0, index, 0, 0, 0, 0, 0, 0), FloatArray(10), t, utf8(key))

    fun conversionFocus(forward: Boolean): List<Action> =
        send(intArrayOf(EventKind.CONVERSION_FOCUS, 0, if (forward) 1 else 0, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L)

    fun conversionResize(grow: Boolean): List<Action> =
        send(intArrayOf(EventKind.CONVERSION_RESIZE, 0, if (grow) 1 else 0, 0, 0, 0, 0, 0, 0), FloatArray(10), 0L)

    fun pickSuggestion(index: Int, t: Long): List<Action> =
        send(intArrayOf(EventKind.PICK_SUGGESTION, 0, index, 0, 0, 0, 0, 0, 0), FloatArray(10), t)

    fun context(beforeCursor: String, purpose: Int, noLearning: Boolean, hasSelection: Boolean): List<Action> {
        val flags = intArrayOf(if (noLearning) 1 else 0, if (hasSelection) 1 else 0)
        val ints = intArrayOf(EventKind.CONTEXT, 0, 0, 0, 0, 0, purpose, 0, flags[0], flags[1])
        return send(ints, FloatArray(10), 0L, utf8(beforeCursor))
    }

    fun setGeometry(
        screen: String,
        area: RectF,
        width: Float,
        height: Float,
        radius: Float,
        keys: List<KeyPlace>,
    ): List<Action> {
        val floats = floatArrayOf(0f, 0f, area.left, area.top, area.width(), area.height(), width / 2f, height / 2f, radius, 0f)
        val ids = Array(keys.size) { utf8(keys[it].id) }
        val rects = FloatArray(keys.size * 4)
        keys.forEachIndexed { i, k ->
            rects[4 * i] = k.left
            rects[4 * i + 1] = k.top
            rects[4 * i + 2] = k.width
            rects[4 * i + 3] = k.height
        }
        val ints = intArrayOf(EventKind.SET_GEOMETRY, 0, 0, 0, 0, 0, 0, 0, 0)
        return send(ints, floats, 0L, utf8(screen), ids, rects)
    }

    fun setWheel(startAngle: Float, perKey: Map<String, Float>, shareEmpty: List<String>): List<Action> {
        val floats = FloatArray(10)
        floats[9] = startAngle
        val entries = perKey.entries.toList()
        val ids = Array(entries.size) { utf8(entries[it].key) }
        val angles = FloatArray(entries.size) { entries[it].value }
        val ints = intArrayOf(EventKind.SET_WHEEL, 0, 0, 0, 0, 0, 0, 0, 0)
        val shared = Array(shareEmpty.size) { utf8(shareEmpty[it]) }
        return send(ints, floats, 0L, null, shared, null, ids, angles)
    }

    override fun close() {
        if (handle != 0L) {
            Native.free(handle)
            handle = 0L
        }
    }

    private fun send(
        ints: IntArray,
        floats: FloatArray,
        t: Long,
        text: ByteArray? = null,
        keyIds: Array<ByteArray>? = null,
        keyRects: FloatArray? = null,
        angleIds: Array<ByteArray>? = null,
        angles: FloatArray? = null,
    ): List<Action> {
        val raw = Native.event(handle, ints, floats, t, text, keyIds, keyRects, angleIds, angles)
        val buffer = ByteBuffer.wrap(raw).order(ByteOrder.nativeOrder())
        val status = buffer.int
        if (status != Status.OK) {
            throw CoreException(status, lastError())
        }
        val count = buffer.int
        val actions = ArrayList<Action>(count)
        repeat(count) {
            val kind = buffer.int
            val feedback = buffer.int
            val at = buffer.long
            val bytes = ByteArray(buffer.int)
            buffer.get(bytes)
            actions.add(Action(kind, feedback, at, bytes))
        }
        return actions
    }

    private fun checked(raw: ByteArray): String {
        val status = ByteBuffer.wrap(raw).order(ByteOrder.nativeOrder()).int
        if (status != Status.OK) {
            throw CoreException(status, lastError())
        }
        return body(raw)
    }

    companion object {
        fun create(master: ByteArray, layouts: List<ByteArray>, settings: ByteArray): Engine {
            val result = Native.newEngine(master, layouts.toTypedArray(), settings)
            val engine = Engine(result[0])
            val status = result[1].toInt()
            if (status != Status.OK) {
                val errors = engine.lastError()
                engine.close()
                throw CoreException(status, errors)
            }
            return engine
        }

        fun checkPack(manifest: ByteArray, signature: ByteArray, files: Map<String, ByteArray>, keys: ByteArray): Pair<Int, String> {
            val paths = files.keys.toList()
            val raw = Native.checkPack(
                manifest,
                signature,
                Array(paths.size) { utf8(paths[it]) },
                Array(paths.size) { files.getValue(paths[it]) },
                keys,
            )
            val status = ByteBuffer.wrap(raw).order(ByteOrder.nativeOrder()).int
            return status to body(raw)
        }

        fun tomlToJson(toml: ByteArray): JSONObject {
            val raw = Native.tomlToJson(toml)
            val status = ByteBuffer.wrap(raw).order(ByteOrder.nativeOrder()).int
            if (status != Status.OK) {
                throw CoreException(status, body(raw))
            }
            return JSONObject(body(raw))
        }

        fun utf8(text: String): ByteArray = text.toByteArray(Charsets.UTF_8)

        private fun body(raw: ByteArray): String =
            if (raw.size <= 4) "" else String(raw, 4, raw.size - 4, Charsets.UTF_8)
    }
}
