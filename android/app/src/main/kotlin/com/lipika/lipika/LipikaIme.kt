package com.lipika.lipika

import android.content.Context
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.text.SpannableString
import android.text.Spanned
import android.text.style.BackgroundColorSpan
import android.text.style.UnderlineSpan
import android.util.Log
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.TextView
import java.io.File
import java.security.MessageDigest
import java.util.Locale
import java.util.TimeZone

class LipikaIme : InputMethodService(), KeyboardView.Host {

    override var engine: Engine? = null
        private set
    override var level: Int = 1
        private set
    override var suggestionsOn: Boolean = false
        private set

    private lateinit var hive: Hive
    private var keyboard: KeyboardView? = null
    private var builtVersion = -1
    private val handler = Handler(Looper.getMainLooper())

    override var layouts: List<LayoutInfo> = emptyList()
        private set
    private var generation = 0
    private var emojiData: EmojiData? = null
    private var emojiLoading = false

    private class EmojiData(val list: ByteArray?, val names: List<Pair<String, ByteArray>>)

    override fun onCreate() {
        super.onCreate()
        hive = Prefs.hive(this)
        build()
    }

    override fun onDestroy() {
        generation += 1
        handler.removeCallbacksAndMessages(null)
        engine?.close()
        engine = null
        super.onDestroy()
    }

    private fun build() {
        generation += 1
        val current = generation
        engine?.close()
        engine = null
        builtVersion = Prefs.version(this)
        hive.setPacks(Prefs.placements(this))
        emojiData = null
        level = Prefs.level(this, hive.defaultLevel).coerceIn(1, hive.levels)
        suggestionsOn = Prefs.suggestions(this)
        try {
            val start = Prefs.startup(this)
            val first = Engine.create(start.master, start.layouts, Prefs.settingsToml(this, start.order, false))
            loadTranslations(first)
            val infos = Prefs.fromInfo(first.layoutInfo(), start.files)
            layouts = start.order.mapNotNull { id -> infos.firstOrNull { it.id == id } }
            engine = first
            Thread({ prepare(start, current) }, "lipika-load").start()
        } catch (e: Exception) {
            report(e)
        }
        keyboard?.reset()
    }

    private fun prepare(start: Startup, current: Int) {
        val full = try {
            val created = Engine.create(start.master, start.layouts, Prefs.settingsToml(this, start.order, true))
            loadTranslations(created)
            runCatching { Prefs.asset(this, "speech/und.tsv") }.onSuccess { created.addSpeechSource("und", it) }
            loadWords(created, Prefs.fromInfo(created.layoutInfo(), start.files))
            loadUserData(created)
            created
        } catch (e: Exception) {
            report(e)
            return
        }
        handler.post { handOver(full, current) }
    }

    private fun handOver(full: Engine, current: Int) {
        if (current != generation) {
            full.close()
            return
        }
        val old = engine
        try {
            emojiData?.let { addEmoji(full, it) }
            val active = old?.state()?.optString("layout") ?: ""
            if (active.isNotEmpty() && active != full.state().optString("layout")) {
                full.selectLayout(active)
            }
        } catch (e: Exception) {
            report(e)
        }
        engine = full
        old?.close()
        runCatching { apply(full.setDay(today())) }
        currentInputEditorInfo?.let { sendContext(it) }
        keyboard?.reset()
    }

    private fun loadTranslations(engine: Engine) {
        val locale = Locale.getDefault().language
        runCatching { Prefs.asset(this, "i18n/$locale/core.ftl") }.onSuccess { engine.loadTranslations(locale, it) }
    }

    override fun emojiNeeded() {
        if (emojiLoading || emojiData != null) {
            return
        }
        emojiLoading = true
        val enabledPacks = layouts.mapNotNull { it.pack }.toSet()
        Thread({
            val list = Packs.file(this, EMOJI_PACK, "emoji-test.txt.gz")
            val data = EmojiData(list, emojiNames(enabledPacks))
            handler.post {
                emojiData = data
                emojiLoading = false
                engine?.let { addEmoji(it, data) }
                keyboard?.refresh()
            }
        }, "lipika-emoji").start()
    }

    private fun emojiNames(enabled: Set<String>): List<Pair<String, ByteArray>> {
        val ui = Locale.getDefault().language
        val names = ArrayList<Pair<String, ByteArray>>()
        for (pack in Packs.installed(this)) {
            for (file in pack.emojiNames) {
                val locale = file.removePrefix("names-").substringBefore('.')
                val wanted = pack.id == EMOJI_PACK || pack.id in enabled || locale == ui || locale == "en"
                if (wanted && names.none { it.first == locale }) {
                    Packs.file(this, pack.id, file)?.let { names.add(locale to it) }
                }
            }
        }
        return names
    }

    private fun addEmoji(engine: Engine, data: EmojiData) {
        data.list?.let { engine.addEmojiList(it) }
        for ((locale, bytes) in data.names) {
            engine.addEmojiNames(locale, bytes)
        }
    }

    private fun loadWords(engine: Engine, all: List<LayoutInfo>) {
        for (layout in all) {
            for (file in layout.conversionSources) {
                val data = Prefs.wordData(this, layout.pack, file) ?: continue
                if (engine.addConversionSource(layout.id, data) != Status.OK) {
                    Log.w(TAG, "$file: ${engine.lastError()}")
                }
            }
        }
        if (!suggestionsOn) {
            return
        }
        val kept = HashSet<String>()
        for (layout in all) {
            val sources = layout.wordSources.mapNotNull { source ->
                val data = Prefs.wordData(this, layout.pack, source.file)
                if (data == null) {
                    Log.w(TAG, "${source.file}: missing from the app")
                }
                data?.let { source to it }
            }
            if (sources.isEmpty() || layout.file.isEmpty()) {
                continue
            }
            val layoutBytes = Prefs.layoutBytes(this, LayoutSource(layout.file, layout.pack))
            val name = cacheName(layout.id, layoutBytes, sources)
            kept.add(name)
            val cache = File(filesDir, name)
            if (cache.exists() && engine.loadCompiledLexicon(cache.readBytes()) == Status.OK) {
                continue
            }
            val blob = compileAlone(layout, layoutBytes, sources) ?: continue
            runCatching { cache.writeBytes(blob) }
            if (engine.loadCompiledLexicon(blob) != Status.OK) {
                Log.w(TAG, "${layout.id}: ${engine.lastError()}")
            }
        }
        filesDir.listFiles { f -> f.name.startsWith("lexicon-") && f.name !in kept }?.forEach { it.delete() }
    }

    private fun compileAlone(layout: LayoutInfo, layoutBytes: ByteArray, sources: List<Pair<WordSourceInfo, ByteArray>>): ByteArray? {
        val alone = Engine.create(Prefs.master(this), listOf(layoutBytes), PLAIN_SETTINGS)
        try {
            for ((source, data) in sources) {
                if (alone.addWordSource(layout.id, source.format, source.role, data) != Status.OK) {
                    Log.w(TAG, "${source.file}: ${alone.lastError()}")
                }
            }
            return alone.compileLexicon()
        } finally {
            alone.close()
        }
    }

    private fun cacheName(id: String, layoutBytes: ByteArray, sources: List<Pair<WordSourceInfo, ByteArray>>): String {
        val digest = MessageDigest.getInstance("SHA-256")
        digest.update(layoutBytes)
        for ((source, data) in sources) {
            digest.update(Engine.utf8("${source.file}\u0000${source.format}\u0000${source.role}\u0000"))
            digest.update(data)
        }
        val hex = digest.digest().joinToString("") { "%02x".format(it) }
        return "lexicon-$id-${hex.take(32)}.bin"
    }

    private fun loadUserData(engine: Engine) {
        if (!Prefs.learning(this)) {
            return
        }
        val key = UserKey.get(this) ?: return
        val file = File(filesDir, UserKey.DATA_FILE)
        val blob = if (file.exists()) file.readBytes() else ByteArray(0)
        if (engine.loadUserData(blob, key) != Status.OK) {
            Log.w(TAG, "learning data: ${engine.lastError()}")
            file.renameTo(File(filesDir, "${UserKey.DATA_FILE}.unreadable"))
            engine.loadUserData(ByteArray(0), key)
        }
        key.fill(0)
    }

    private fun today(): Int {
        val now = System.currentTimeMillis()
        val local = now + TimeZone.getDefault().getOffset(now)
        return (local / DAY_MS).toInt()
    }

    override fun onCreateInputView(): View {
        if (engine == null) {
            return TextView(this).apply { text = getString(R.string.engine_failed) }
        }
        val view = KeyboardView(this, this, hive)
        keyboard = view
        view.refresh()
        return view
    }

    override fun onStartInputView(info: EditorInfo, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        if (builtVersion != Prefs.version(this)) {
            build()
            setInputView(onCreateInputView())
        }
        engine?.let { e -> runCatching { apply(e.setDay(today())) } }
        sendContext(info)
        keyboard?.refresh()
    }

    override fun onUpdateSelection(
        oldSelStart: Int,
        oldSelEnd: Int,
        newSelStart: Int,
        newSelEnd: Int,
        candidatesStart: Int,
        candidatesEnd: Int,
    ) {
        super.onUpdateSelection(oldSelStart, oldSelEnd, newSelStart, newSelEnd, candidatesStart, candidatesEnd)
        currentInputEditorInfo?.let { sendContext(it) }
    }

    private fun sendContext(info: EditorInfo) {
        val engine = engine ?: return
        val before = currentInputConnection?.getTextBeforeCursor(CONTEXT_CHARS, 0)?.toString() ?: ""
        val noLearning = info.imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0
        val selected = !currentInputConnection?.getSelectedText(0).isNullOrEmpty()
        try {
            apply(engine.context(before, purpose(info.inputType), noLearning, selected))
        } catch (e: CoreException) {
            report(e)
        }
    }

    private fun purpose(type: Int): Int {
        val variation = type and InputType.TYPE_MASK_VARIATION
        return when (type and InputType.TYPE_MASK_CLASS) {
            InputType.TYPE_CLASS_NUMBER -> FieldPurpose.NUMBER
            InputType.TYPE_CLASS_PHONE -> FieldPurpose.PHONE
            InputType.TYPE_CLASS_TEXT -> when (variation) {
                InputType.TYPE_TEXT_VARIATION_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
                InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD,
                -> FieldPurpose.PASSWORD
                InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
                InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
                -> FieldPurpose.EMAIL
                InputType.TYPE_TEXT_VARIATION_URI -> FieldPurpose.URL
                else -> FieldPurpose.NORMAL
            }
            else -> FieldPurpose.NORMAL
        }
    }

    override fun apply(actions: List<Action>) {
        if (actions.isEmpty()) {
            return
        }
        val ic = currentInputConnection
        var changed = false
        for (action in actions) {
            when (action.kind) {
                ActionKind.COMMIT -> ic?.commitText(action.text, 1)
                ActionKind.SET_COMPOSING -> ic?.setComposingText(composing(action.text), 1)
                ActionKind.FINISH_COMPOSING -> ic?.finishComposingText()
                ActionKind.DELETE_BEFORE -> ic?.deleteSurroundingText(action.text.length, 0)
                ActionKind.STATE_CHANGED -> changed = true
                ActionKind.REQUEST_TIMER -> handler.postAtTime({ fire(action.at) }, action.at)
                ActionKind.FEEDBACK -> keyboard?.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                ActionKind.SAVE_USER_DATA -> save(action.bytes)
                ActionKind.NEXT_LAYOUT -> changed = true
                ActionKind.NEXT_INPUT_METHOD -> nextInputMethod()
                ActionKind.HIDE -> requestHideSelf(0)
                ActionKind.DELETE_SELECTION -> ic?.commitText("", 1)
                ActionKind.SHOW_LAYOUTS -> keyboard?.showLayoutMenu()
                ActionKind.PASS_THROUGH -> Unit
            }
        }
        if (changed) {
            keyboard?.refresh()
        }
    }

    private fun composing(text: String): CharSequence {
        val conversion = runCatching { engine?.state()?.optJSONObject("conversion") }.getOrNull() ?: return text
        val segments = conversion.optJSONArray("segments") ?: return text
        val focus = conversion.optInt("focus", 0)
        val joined = (0 until segments.length()).joinToString("") { segments.getJSONObject(it).optString("text") }
        if (joined != text) {
            return text
        }
        val styled = SpannableString(text)
        var at = 0
        for (i in 0 until segments.length()) {
            val part = segments.getJSONObject(i).optString("text")
            val end = at + part.length
            styled.setSpan(UnderlineSpan(), at, end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            if (i == focus) {
                styled.setSpan(BackgroundColorSpan(FOCUS_COLOR), at, end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
            }
            at = end
        }
        return styled
    }

    private fun save(blob: ByteArray) {
        val temporary = File(filesDir, "${UserKey.DATA_FILE}.new")
        runCatching {
            temporary.writeBytes(blob)
            temporary.renameTo(File(filesDir, UserKey.DATA_FILE))
        }.onFailure { report(it) }
    }

    private fun fire(at: Long) {
        val engine = engine ?: return
        try {
            apply(engine.timer(at))
        } catch (e: CoreException) {
            report(e)
        }
        keyboard?.invalidate()
    }

    @Suppress("DEPRECATION")
    override fun pickInputMethod() {
        val manager = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
        manager.showInputMethodPicker()
    }

    private fun nextInputMethod() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            switchToNextInputMethod(false)
        } else {
            val token = window?.window?.attributes?.token ?: return
            val manager = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
            manager.switchToNextInputMethod(token, false)
        }
    }

    override fun report(error: Throwable) {
        Log.e(TAG, error.message ?: error.toString())
    }

    companion object {
        private const val TAG = "lipika"
        private const val DAY_MS = 86_400_000L
        private const val CONTEXT_CHARS = 256
        private const val EMOJI_PACK = "emoji"
        private const val FOCUS_COLOR = 0x5533B5E5
        private val PLAIN_SETTINGS = "format_version = 1\n".toByteArray(Charsets.UTF_8)
    }
}
