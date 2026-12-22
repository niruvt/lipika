package io.github.niruvt.chakra

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.widget.Toast
import java.util.Locale

class InstallActivity : Activity() {

    private val handler = Handler(Looper.getMainLooper())

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val uri = intent?.data
        if (uri == null) {
            finish()
            return
        }
        Thread({
            val bytes = runCatching { Packs.read(this, uri) }.getOrNull()
            val result = if (bytes == null) PackCheck.Refused(getString(R.string.pack_not_a_pack)) else Packs.check(this, bytes)
            handler.post { if (!isFinishing) show(uri, result) }
        }, "chakra-pack").start()
    }

    private fun show(uri: Uri, result: PackCheck) {
        when (result) {
            is PackCheck.Refused -> AlertDialog.Builder(this)
                .setTitle(R.string.pack_refused)
                .setMessage(result.reason)
                .setPositiveButton(android.R.string.ok) { _, _ -> finish() }
                .setOnCancelListener { finish() }
                .show()
            is PackCheck.Accepted -> {
                val name = result.pack.optString("name")
                val size = String.format(Locale.ROOT, "%.1f", result.size / BYTES_PER_MB)
                val installed = Packs.installed(this).firstOrNull { it.id == result.pack.optString("id") }
                val question = if (installed == null) {
                    getString(R.string.pack_install_question, name, size)
                } else {
                    getString(R.string.pack_update_question, name, installed.version, result.pack.optInt("version"), size)
                }
                AlertDialog.Builder(this)
                    .setMessage(question)
                    .setPositiveButton(R.string.pack_install) { _, _ -> install(uri, result) }
                    .setNegativeButton(android.R.string.cancel) { _, _ -> finish() }
                    .setOnCancelListener { finish() }
                    .show()
            }
        }
    }

    private fun install(uri: Uri, accepted: PackCheck.Accepted) {
        Thread({
            val ok = runCatching { Packs.install(this, accepted) }.isSuccess
            handler.post {
                if (!ok) {
                    Toast.makeText(this, R.string.pack_install_failed, Toast.LENGTH_LONG).show()
                    finish()
                    return@post
                }
                Toast.makeText(this, getString(R.string.pack_installed, accepted.pack.optString("name")), Toast.LENGTH_SHORT).show()
                offerDelete(uri)
            }
        }, "chakra-pack-install").start()
    }

    private fun offerDelete(uri: Uri) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R && uri.authority == MediaStore.AUTHORITY) {
            val request = runCatching { MediaStore.createDeleteRequest(contentResolver, listOf(uri)) }.getOrNull()
            if (request != null) {
                runCatching { startIntentSenderForResult(request.intentSender, DELETE_REQUEST, null, 0, 0, 0) }
                    .onFailure { finish() }
                return
            }
        }
        val document = DocumentsContract.isDocumentUri(this, uri)
        if (!document) {
            finish()
            return
        }
        AlertDialog.Builder(this)
            .setMessage(R.string.pack_delete_download)
            .setPositiveButton(R.string.pack_delete) { _, _ ->
                runCatching { DocumentsContract.deleteDocument(contentResolver, uri) }
                finish()
            }
            .setNegativeButton(R.string.keep) { _, _ -> finish() }
            .setOnCancelListener { finish() }
            .show()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == DELETE_REQUEST) {
            finish()
        }
    }

    companion object {
        private const val DELETE_REQUEST = 1
        private const val BYTES_PER_MB = 1048576.0
    }
}
