package io.github.niruvt.chakra

import android.content.Context
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.text.InputType
import android.util.Log
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.TextView
import java.io.File
import java.util.Locale
import java.util.TimeZone

class ChakraIme : InputMethodService(), KeyboardView.Host {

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

    override fun onCreate() {
        super.onCreate()
        hive = Hive(Engine.tomlToJson(Prefs.asset(this, HIVE)))
        build()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        engine?.close()
        engine = null
        super.onDestroy()
    }

    private fun build() {
        engine?.close()
        engine = null
        builtVersion = Prefs.version(this)
        level = Prefs.level(this, hive.defaultLevel).coerceIn(1, hive.levels)
        suggestionsOn = Prefs.suggestions(this)
        try {
            val all = Prefs.layouts(this)
            val files = all.map { Prefs.asset(this, "layouts/${it.file}") }
            val created = Engine.create(Prefs.master(this), files, Prefs.settingsToml(this, all))
            loadOptional(created)
            loadWords(created, all)
            loadUserData(created)
            engine = created
        } catch (e: Exception) {
            report(e)
        }
        keyboard?.reset()
    }

    private fun loadOptional(engine: Engine) {
        val locale = Locale.getDefault().language
        runCatching { Prefs.asset(this, "i18n/$locale/core.ftl") }.onSuccess { engine.loadTranslations(locale, it) }
        runCatching { Prefs.asset(this, "speech/und.tsv") }.onSuccess { engine.addSpeechSource("und", it) }
        Prefs.data(this, "emoji/emoji-test.txt.gz")?.let { engine.addEmojiList(it) }
        for (name in setOf(locale, "en")) {
            Prefs.data(this, "emoji/names-$name.tsv.gz")?.let { engine.addEmojiNames(name, it) }
        }
    }

    private fun loadWords(engine: Engine, all: List<LayoutInfo>) {
        for (layout in all) {
            for (file in layout.conversionSources) {
                val data = Prefs.data(this, "words/$file") ?: continue
                if (engine.addConversionSource(layout.id, data) != Status.OK) {
                    Log.w(TAG, "$file: ${engine.lastError()}")
                }
            }
        }
        if (!suggestionsOn) {
            return
        }
        val stamp = runCatching { packageManager.getPackageInfo(packageName, 0).lastUpdateTime }.getOrDefault(0L)
        val cache = File(filesDir, "lexicon-$stamp-${Prefs.version(this)}.bin")
        if (cache.exists() && engine.loadCompiledLexicon(cache.readBytes()) == Status.OK) {
            return
        }
        filesDir.listFiles { f -> f.name.startsWith("lexicon-") }?.forEach { it.delete() }
        for (layout in all) {
            for (source in layout.wordSources) {
                val data = Prefs.data(this, "words/${source.file}")
                if (data == null) {
                    Log.w(TAG, "${source.file}: missing from the app")
                    continue
                }
                val status = engine.addWordSource(layout.id, source.format, source.role, data)
                if (status != Status.OK) {
                    Log.w(TAG, "${source.file}: ${engine.lastError()}")
                }
            }
        }
        engine.compileLexicon()?.let { runCatching { cache.writeBytes(it) } }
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
                ActionKind.SET_COMPOSING -> ic?.setComposingText(action.text, 1)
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
        private const val TAG = "Chakra"
        private const val HIVE = "shell/hive.toml"
        private const val DAY_MS = 86_400_000L
        private const val CONTEXT_CHARS = 256
    }
}
