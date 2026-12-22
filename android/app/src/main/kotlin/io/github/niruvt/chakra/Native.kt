package io.github.niruvt.chakra

object Native {
    init {
        System.loadLibrary("chakra_bridge")
    }

    @JvmStatic
    external fun newEngine(master: ByteArray, layouts: Array<ByteArray>, settings: ByteArray): LongArray

    @JvmStatic
    external fun free(handle: Long)

    @JvmStatic
    external fun event(
        handle: Long,
        ints: IntArray,
        floats: FloatArray,
        t: Long,
        text: ByteArray?,
        keyIds: Array<ByteArray>?,
        keyRects: FloatArray?,
        angleIds: Array<ByteArray>?,
        angles: FloatArray?,
    ): ByteArray

    @JvmStatic
    external fun query(handle: Long, which: Int, first: ByteArray?, second: ByteArray?): ByteArray

    @JvmStatic
    external fun load(handle: Long, which: Int, first: ByteArray?, second: ByteArray?): Int

    @JvmStatic
    external fun addWordSource(
        handle: Long,
        layout: ByteArray,
        format: ByteArray,
        role: ByteArray,
        data: ByteArray,
    ): Int

    @JvmStatic
    external fun compileLexicon(handle: Long): ByteArray

    @JvmStatic
    external fun tomlToJson(toml: ByteArray): ByteArray

    @JvmStatic
    external fun checkPack(
        manifest: ByteArray,
        signature: ByteArray,
        paths: Array<ByteArray>,
        contents: Array<ByteArray>,
        keys: ByteArray,
    ): ByteArray

    @JvmStatic
    external fun unicodeVersion(): IntArray
}
