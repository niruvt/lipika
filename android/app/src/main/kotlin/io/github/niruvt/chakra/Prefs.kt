package io.github.niruvt.chakra

import android.content.Context
import android.content.SharedPreferences
import org.json.JSONObject
import java.util.Locale

class LayoutInfo(val id: String, val name: String, val file: String)

object Prefs {
    private const val NAME = "chakra"
    private const val ENABLED = "enabled"
    private const val LEVEL = "level"
    private const val VERSION = "version"
    private const val MASTER = "layouts/keyboards.toml"

    fun of(context: Context): SharedPreferences = context.getSharedPreferences(NAME, Context.MODE_PRIVATE)

    fun asset(context: Context, path: String): ByteArray = context.assets.open(path).use { it.readBytes() }

    fun layouts(context: Context): List<LayoutInfo> {
        val master = Engine.tomlToJson(asset(context, MASTER))
        val files = master.getJSONArray("layouts")
        return (0 until files.length()).map { i ->
            val file = files.getString(i)
            val header = Engine.tomlToJson(asset(context, "layouts/$file")).getJSONObject("layout")
            LayoutInfo(header.getString("id"), header.getString("name"), file)
        }
    }

    fun master(context: Context): ByteArray = asset(context, MASTER)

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

    fun version(context: Context): Int = of(context).getInt(VERSION, 0)

    fun settingsToml(context: Context, all: List<LayoutInfo>): ByteArray {
        val enabled = enabled(context, all).joinToString(", ") { JSONObject.quote(it) }
        val locale = JSONObject.quote(Locale.getDefault().language.ifEmpty { "en" })
        val text = "format_version = 1\n\n[global]\nui_locales = [$locale]\nenabled = [$enabled]\n"
        return text.toByteArray(Charsets.UTF_8)
    }
}
