package io.github.niruvt.chakra

import android.content.Context
import android.os.Build
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

object UserKey {
    private const val STORE = "AndroidKeyStore"
    private const val ALIAS = "chakra-user-data"
    private const val WRAPPED = "wrapped_user_key"
    private const val KEY_BYTES = 32
    private const val TAG_BITS = 128
    private const val TRANSFORMATION = "AES/GCM/NoPadding"
    const val DATA_FILE = "user-data.bin"

    fun get(context: Context): ByteArray? {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) {
            return null
        }
        return runCatching { unwrapOrCreate(context) }.getOrNull()
    }

    fun forget(context: Context) {
        Prefs.of(context).edit().remove(WRAPPED).apply()
        File(context.filesDir, DATA_FILE).delete()
    }

    private fun unwrapOrCreate(context: Context): ByteArray {
        val master = masterKey()
        val stored = Prefs.of(context).getString(WRAPPED, null)
        if (stored != null) {
            val bytes = Base64.decode(stored, Base64.NO_WRAP)
            val ivSize = bytes[0].toInt()
            val iv = bytes.copyOfRange(1, 1 + ivSize)
            val sealed = bytes.copyOfRange(1 + ivSize, bytes.size)
            val cipher = Cipher.getInstance(TRANSFORMATION)
            cipher.init(Cipher.DECRYPT_MODE, master, GCMParameterSpec(TAG_BITS, iv))
            return cipher.doFinal(sealed)
        }
        val key = ByteArray(KEY_BYTES).also { SecureRandom().nextBytes(it) }
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, master)
        val iv = cipher.iv
        val sealed = cipher.doFinal(key)
        val packed = byteArrayOf(iv.size.toByte()) + iv + sealed
        Prefs.of(context).edit().putString(WRAPPED, Base64.encodeToString(packed, Base64.NO_WRAP)).apply()
        return key
    }

    private fun masterKey(): SecretKey {
        val store = KeyStore.getInstance(STORE).apply { load(null) }
        (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, STORE)
        val spec = KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .build()
        generator.init(spec)
        return generator.generateKey()
    }
}
