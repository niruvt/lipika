package io.github.niruvt.chakra

import android.content.Context
import android.content.SharedPreferences
import org.json.JSONObject
import java.util.Locale

class WordSourceInfo(val file: String, val format: String, val role: String)

class LayoutInfo(
    val id: String,
    val name: String,
    val file: String,
    val wordSources: List<WordSourceInfo>,
    val conversionSources: List<String>,
)

object Prefs {
    private const val NAME = "chakra"
    private const val ENABLED = "enabled"
    private const val LEVEL = "level"
    private const val VERSION = "version"
    private const val SUGGESTIONS = "suggestions"
    private const val BACKSPACE_QUICK = "backspace_quick_ms"
    const val DEFAULT_BACKSPACE_QUICK = 300
    private const val LEARNING = "learning"
    private const val SWIPE = "swipe"
    private const val ORDER = "order"
    private const val THEME = "theme"
    private const val CHAKRA_DELAY = "chakra_delay"
    const val DEFAULT_CHAKRA_DELAY = 70
    private const val MASTER = "layouts/keyboards.toml"

    fun of(context: Context): SharedPreferences = context.getSharedPreferences(NAME, Context.MODE_PRIVATE)

    fun asset(context: Context, path: String): ByteArray = context.assets.open(path).use { it.readBytes() }

    fun layouts(context: Context): List<LayoutInfo> {
        val master = Engine.tomlToJson(asset(context, MASTER))
        val files = master.getJSONArray("layouts")
        return (0 until files.length()).map { i ->
            val file = files.getString(i)
            val root = Engine.tomlToJson(asset(context, "layouts/$file"))
            val header = root.getJSONObject("layout")
            val list = header.optJSONArray("word_sources")
            val listed = (0 until (list?.length() ?: 0)).map { k ->
                val w = list!!.getJSONObject(k)
                WordSourceInfo(w.getString("file"), w.getString("format"), w.optString("role", "words"))
            }
            val affixes = root.optJSONObject("inflection")?.optString("affixes", "") ?: ""
            val rules = if (affixes.isEmpty()) emptyList() else listOf(WordSourceInfo(affixes, "hunspell", "affixes"))
            val sources = rules + listed
            val table = header.optJSONObject("conversion")?.optJSONArray("sources")
            val conversion = (0 until (table?.length() ?: 0)).map { k -> table!!.getJSONObject(k).getString("file") }
            LayoutInfo(header.getString("id"), header.getString("name"), file, sources, conversion)
        }
    }

    fun data(context: Context, path: String): ByteArray? =
        runCatching { asset(context, path) }.getOrNull()
            ?: runCatching { asset(context, path.removeSuffix(".gz")) }.getOrNull()

    fun master(context: Context): ByteArray = asset(context, MASTER)

    fun ordered(context: Context, all: List<LayoutInfo>): List<LayoutInfo> {
        val saved = of(context).getString(ORDER, "")!!.split(',').filter { it.isNotEmpty() }
        val known = saved.mapNotNull { id -> all.firstOrNull { it.id == id } }
        return known + all.filter { it !in known }
    }

    fun setOrder(context: Context, ids: List<String>) {
        of(context).edit().putString(ORDER, ids.joinToString(",")).putInt(VERSION, version(context) + 1).apply()
    }

    fun theme(context: Context): String = of(context).getString(THEME, "")!!

    fun setTheme(context: Context, id: String) {
        of(context).edit().putString(THEME, id).putInt(VERSION, version(context) + 1).apply()
    }

    fun chakraDelay(context: Context): Int = of(context).getInt(CHAKRA_DELAY, DEFAULT_CHAKRA_DELAY)

    fun setChakraDelay(context: Context, ms: Int) {
        of(context).edit().putInt(CHAKRA_DELAY, ms).apply()
    }

    fun enabled(context: Context, all: List<LayoutInfo>): List<String> {
        val chosen = of(context).getStringSet(ENABLED, null) ?: return all.map { it.id }
        val kept = all.map { it.id }.filter { it in chosen }
        return kept.ifEmpty { all.map { it.id } }
    }

    fun setEnabled(context: Context, ids: Set<String>) {
        of(context).edit().putStringSet(ENABLED, ids).putInt(VERSION, version(context) + 1).apply()
    }

    fun level(context: Context, default: Int): Int = of(context).getInt(LEVEL, default)

    fun setLevel(context: Context, level: Int) {
        of(context).edit().putInt(LEVEL, level).putInt(VERSION, version(context) + 1).apply()
    }

    fun suggestions(context: Context): Boolean = of(context).getBoolean(SUGGESTIONS, false)

    fun backspaceQuick(context: Context): Int = of(context).getInt(BACKSPACE_QUICK, DEFAULT_BACKSPACE_QUICK)

    fun setBackspaceQuick(context: Context, ms: Int) {
        of(context).edit().putInt(BACKSPACE_QUICK, ms).putInt(VERSION, version(context) + 1).apply()
    }

    fun setFlag(context: Context, name: String, value: Boolean) {
        of(context).edit().putBoolean(name, value).putInt(VERSION, version(context) + 1).apply()
    }

    const val SUGGESTIONS_FLAG = SUGGESTIONS
    const val LEARNING_FLAG = LEARNING
    const val SWIPE_FLAG = SWIPE

    fun swipe(context: Context): Boolean = of(context).getBoolean(SWIPE, false)

    fun learning(context: Context): Boolean = of(context).getBoolean(LEARNING, false)

    fun touch(context: Context) {
        of(context).edit().putInt(VERSION, version(context) + 1).apply()
    }

    fun version(context: Context): Int = of(context).getInt(VERSION, 0)

    fun settingsToml(context: Context, all: List<LayoutInfo>): ByteArray {
        val enabled = enabled(context, all).joinToString(", ") { JSONObject.quote(it) }
        val locale = JSONObject.quote(Locale.getDefault().language.ifEmpty { "en" })
        val order = ordered(context, all).joinToString(", ") { JSONObject.quote(it.id) }
        val text = StringBuilder("format_version = 1\n\n[global]\nui_locales = [$locale]\nenabled = [$enabled]\nlayout_order = [$order]\nbackspace_quick_ms = ${backspaceQuick(context)}\n")
        if (suggestions(context) || learning(context) || swipe(context)) {
            for (layout in all) {
                text.append("\n[layout.${JSONObject.quote(layout.id)}]\n")
                text.append("suggestions = ${suggestions(context)}\n")
                text.append("learning = ${learning(context)}\n")
                text.append("swipe = ${swipe(context)}\n")
            }
        }
        return text.toString().toByteArray(Charsets.UTF_8)
    }
}
