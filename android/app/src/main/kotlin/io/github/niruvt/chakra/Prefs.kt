package io.github.niruvt.chakra

import android.content.Context
import android.content.SharedPreferences
import org.json.JSONArray
import org.json.JSONObject
import java.util.Locale

class WordSourceInfo(val file: String, val format: String, val role: String)

class LayoutInfo(
    val id: String,
    val name: String,
    val file: String,
    val wordSources: List<WordSourceInfo>,
    val conversionSources: List<String>,
    val shortName: String = "",
)

class Startup(
    val master: ByteArray,
    val files: Map<String, String>,
    val layouts: List<ByteArray>,
    val order: List<String>,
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
    private const val LAYOUT_FILES = "layout_files"
    private const val LAYOUT_FILES_STAMP = "layout_files_stamp"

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

    fun layoutFiles(context: Context): Map<String, String> {
        val prefs = of(context)
        val stamp = installStamp(context)
        val saved = prefs.getString(LAYOUT_FILES, null)
        if (saved != null && prefs.getLong(LAYOUT_FILES_STAMP, -1L) == stamp) {
            val pairs = runCatching { JSONArray(saved) }.getOrNull()
            if (pairs != null) {
                val out = LinkedHashMap<String, String>()
                for (i in 0 until pairs.length()) {
                    val pair = pairs.getJSONArray(i)
                    out[pair.getString(0)] = pair.getString(1)
                }
                return out
            }
        }
        val files = Engine.tomlToJson(asset(context, MASTER)).getJSONArray("layouts")
        val out = LinkedHashMap<String, String>()
        val pairs = JSONArray()
        for (i in 0 until files.length()) {
            val file = files.getString(i)
            val id = Engine.tomlToJson(asset(context, "layouts/$file")).getJSONObject("layout").getString("id")
            out[id] = file
            pairs.put(JSONArray().put(id).put(file))
        }
        prefs.edit().putString(LAYOUT_FILES, pairs.toString()).putLong(LAYOUT_FILES_STAMP, stamp).apply()
        return out
    }

    fun startup(context: Context): Startup {
        val files = layoutFiles(context)
        val ids = files.keys.toList()
        val enabled = enabledIds(context, ids)
        val loaded = ids.filter { it in enabled }
        val names = loaded.map { files.getValue(it) }
        return Startup(
            masterFor(context, names),
            files,
            names.map { asset(context, "layouts/$it") },
            orderedIds(context, ids).filter { it in enabled },
        )
    }

    fun masterFor(context: Context, files: List<String>): ByteArray {
        val master = Engine.tomlToJson(asset(context, MASTER))
        val text = StringBuilder("format_version = 1\nlayouts = [")
        text.append(files.joinToString(", ") { JSONObject.quote(it) }).append("]\n")
        if (master.has("emoji")) {
            text.append("emoji = ${master.getBoolean("emoji")}\n")
        }
        return text.toString().toByteArray(Charsets.UTF_8)
    }

    fun fromInfo(info: JSONArray, files: Map<String, String>): List<LayoutInfo> =
        (0 until info.length()).map { i ->
            val layout = info.getJSONObject(i)
            val id = layout.getString("id")
            val list = layout.optJSONArray("word_sources")
            val listed = (0 until (list?.length() ?: 0)).map { k ->
                val w = list!!.getJSONObject(k)
                WordSourceInfo(w.getString("file"), w.getString("format"), w.optString("role", "words"))
            }
            val affixes = if (layout.isNull("affixes")) "" else layout.optString("affixes", "")
            val rules = if (affixes.isEmpty()) emptyList() else listOf(WordSourceInfo(affixes, "hunspell", "affixes"))
            val table = layout.optJSONArray("conversion_sources")
            val conversion = (0 until (table?.length() ?: 0)).map { k -> table!!.getJSONObject(k).getString("file") }
            LayoutInfo(id, layout.getString("name"), files[id] ?: "", rules + listed, conversion, layout.optString("short_name", ""))
        }

    private fun installStamp(context: Context): Long =
        runCatching { context.packageManager.getPackageInfo(context.packageName, 0).lastUpdateTime }.getOrDefault(0L)

    fun data(context: Context, path: String): ByteArray? =
        runCatching { asset(context, path) }.getOrNull()
            ?: runCatching { asset(context, path.removeSuffix(".gz")) }.getOrNull()

    fun master(context: Context): ByteArray = asset(context, MASTER)

    fun ordered(context: Context, all: List<LayoutInfo>): List<LayoutInfo> {
        val ids = orderedIds(context, all.map { it.id })
        return ids.map { id -> all.first { it.id == id } }
    }

    fun orderedIds(context: Context, ids: List<String>): List<String> {
        val saved = of(context).getString(ORDER, "")!!.split(',').filter { it.isNotEmpty() }
        val known = saved.filter { it in ids }.distinct()
        return known + ids.filter { it !in known }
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

    fun enabled(context: Context, all: List<LayoutInfo>): List<String> = enabledIds(context, all.map { it.id })

    fun enabledIds(context: Context, ids: List<String>): List<String> {
        val chosen = of(context).getStringSet(ENABLED, null) ?: return ids
        val kept = ids.filter { it in chosen }
        return kept.ifEmpty { ids }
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

    fun settingsToml(context: Context, order: List<String>, full: Boolean): ByteArray {
        val listed = order.joinToString(", ") { JSONObject.quote(it) }
        val locale = JSONObject.quote(Locale.getDefault().language.ifEmpty { "en" })
        val text = StringBuilder("format_version = 1\n\n[global]\nui_locales = [$locale]\nenabled = [$listed]\nlayout_order = [$listed]\nbackspace_quick_ms = ${backspaceQuick(context)}\n")
        val suggest = full && suggestions(context)
        val learn = full && learning(context)
        if (suggest || learn || swipe(context)) {
            for (id in order) {
                text.append("\n[layout.${JSONObject.quote(id)}]\n")
                text.append("suggestions = $suggest\n")
                text.append("learning = $learn\n")
                text.append("swipe = ${swipe(context)}\n")
            }
        }
        return text.toString().toByteArray(Charsets.UTF_8)
    }
}
