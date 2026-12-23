package com.lipika.lipika

import android.content.Context
import android.net.Uri
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.util.zip.ZipInputStream

class InstalledPack(
    val id: String,
    val name: String,
    val version: Int,
    val size: Long,
    val layoutFiles: List<String>,
    val emojiNames: List<String>,
)

sealed class PackCheck {
    class Accepted(val pack: JSONObject, val files: Map<String, ByteArray>, val size: Long) : PackCheck()
    class Refused(val reason: String) : PackCheck()
}

object Packs {
    const val MIME = "application/vnd.lipika.pack"
    private const val KEYS = "keys/pack-public-key.hex"
    private const val MAX_PACK_BYTES = 64L * 1024 * 1024
    private const val MAX_UNPACKED_BYTES = 256L * 1024 * 1024
    private const val MAX_ENTRIES = 260
    private const val KEY_BYTES = 32

    fun root(context: Context): File = File(context.filesDir, "packs")

    fun dir(context: Context, id: String): File = File(root(context), id)

    fun file(context: Context, pack: String, name: String): ByteArray? =
        File(dir(context, pack), name).takeIf { it.isFile }?.readBytes()

    fun installed(context: Context): List<InstalledPack> {
        val folders = root(context).listFiles { f -> f.isDirectory && !f.name.startsWith(".") } ?: return emptyList()
        return folders.sortedBy { it.name }.mapNotNull { folder ->
            val manifest = File(folder, "pack.toml").takeIf { it.isFile } ?: return@mapNotNull null
            runCatching {
                val root = Engine.tomlToJson(manifest.readBytes())
                val files = root.optJSONArray("file") ?: JSONArray()
                val entries = (0 until files.length()).map { files.getJSONObject(it) }
                fun withRole(role: String) = entries.filter { it.optString("role") == role }.map { it.getString("path") }
                InstalledPack(
                    root.getString("id"),
                    root.getString("name"),
                    root.getInt("version"),
                    folder.listFiles()?.sumOf { it.length() } ?: 0L,
                    withRole("layout"),
                    withRole("emoji_names"),
                )
            }.getOrNull()
        }
    }

    fun trustedKeys(context: Context): ByteArray {
        val text = runCatching { Prefs.asset(context, KEYS).toString(Charsets.UTF_8) }.getOrDefault("")
        val out = ByteArrayOutputStream()
        for (line in text.lines().map { it.trim() }.filter { it.length == KEY_BYTES * 2 }) {
            val key = runCatching { ByteArray(KEY_BYTES) { line.substring(it * 2, it * 2 + 2).toInt(16).toByte() } }.getOrNull()
            key?.let { out.write(it) }
        }
        return out.toByteArray()
    }

    fun read(context: Context, uri: Uri): ByteArray? {
        val input = context.contentResolver.openInputStream(uri) ?: return null
        input.use {
            val out = ByteArrayOutputStream()
            val chunk = ByteArray(64 * 1024)
            while (true) {
                val n = it.read(chunk)
                if (n < 0) {
                    break
                }
                out.write(chunk, 0, n)
                if (out.size() > MAX_PACK_BYTES) {
                    return null
                }
            }
            return out.toByteArray()
        }
    }

    private fun unzip(bytes: ByteArray): Map<String, ByteArray>? {
        val out = LinkedHashMap<String, ByteArray>()
        var total = 0L
        ZipInputStream(ByteArrayInputStream(bytes)).use { zip ->
            while (true) {
                val entry = zip.nextEntry ?: break
                val name = entry.name
                if (entry.isDirectory || name.contains('/') || name.contains('\\') || name.startsWith(".") ||
                    name in out || out.size >= MAX_ENTRIES
                ) {
                    return null
                }
                val data = ByteArrayOutputStream()
                val chunk = ByteArray(64 * 1024)
                while (true) {
                    val n = zip.read(chunk)
                    if (n < 0) {
                        break
                    }
                    total += n
                    if (total > MAX_UNPACKED_BYTES) {
                        return null
                    }
                    data.write(chunk, 0, n)
                }
                out[name] = data.toByteArray()
            }
        }
        return out
    }

    fun check(context: Context, bytes: ByteArray): PackCheck {
        val entries = runCatching { unzip(bytes) }.getOrNull()
            ?: return PackCheck.Refused(context.getString(R.string.pack_not_a_pack))
        val manifest = entries["pack.toml"] ?: return PackCheck.Refused(context.getString(R.string.pack_not_a_pack))
        val signature = entries["pack.sig"] ?: return PackCheck.Refused(context.getString(R.string.pack_not_a_pack))
        val files = entries.filterKeys { it != "pack.toml" && it != "pack.sig" }
        val keys = trustedKeys(context)
        if (keys.isEmpty()) {
            return PackCheck.Refused(context.getString(R.string.pack_no_key))
        }
        val (status, body) = Engine.checkPack(manifest, signature, files, keys)
        if (status != Status.OK) {
            val errors = runCatching { JSONArray(body) }.getOrDefault(JSONArray())
            val text = (0 until errors.length()).joinToString("\n") { errors.getJSONObject(it).optString("text") }
            return PackCheck.Refused(text.ifBlank { context.getString(R.string.pack_not_a_pack) })
        }
        return PackCheck.Accepted(JSONObject(body), entries, bytes.size.toLong())
    }

    fun install(context: Context, accepted: PackCheck.Accepted) {
        val id = accepted.pack.getString("id")
        val root = root(context)
        root.mkdirs()
        val staging = File(root, ".$id.new")
        staging.deleteRecursively()
        staging.mkdirs()
        for ((name, data) in accepted.files) {
            File(staging, name).writeBytes(data)
        }
        val target = dir(context, id)
        val old = File(root, ".$id.old")
        old.deleteRecursively()
        if (target.exists() && !target.renameTo(old)) {
            target.deleteRecursively()
        }
        if (!staging.renameTo(target)) {
            staging.copyRecursively(target, overwrite = true)
            staging.deleteRecursively()
        }
        old.deleteRecursively()
        Prefs.packsChanged(context)
    }

    fun remove(context: Context, pack: InstalledPack) {
        val gone = Prefs.layoutFiles(context).filterValues { it.pack == pack.id }.keys
        Prefs.disable(context, gone)
        dir(context, pack.id).deleteRecursively()
        Prefs.packsChanged(context)
    }

    fun pageUrl(context: Context): String {
        val installed = installed(context).joinToString(",") { "${it.id}:${it.version}" }
        val base = context.getString(R.string.pack_page_url)
        return if (installed.isEmpty()) base else "$base?installed=$installed"
    }
}
