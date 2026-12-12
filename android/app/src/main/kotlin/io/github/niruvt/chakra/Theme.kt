package io.github.niruvt.chakra

import android.content.Context
import android.graphics.Color

class Theme(
    val id: String,
    val primary: Int,
    val primaryLight: Int,
    val neutral: Int,
    val background: Int,
) {
    val special: Int = shifted(neutral, if (value(neutral) > HALF) -SPECIAL_SHIFT else SPECIAL_SHIFT)
    val keyStroke: Int get() = stroke(background, neutral)
    val specialStroke: Int get() = stroke(background, special)

    fun textOn(fill: Int): Int {
        val brightness = (Color.red(fill) * 299 + Color.green(fill) * 587 + Color.blue(fill) * 114) / 1000.0
        return if (brightness > BRIGHT) TEXT_DARK else TEXT_LIGHT
    }

    companion object {
        private const val HALF = 0.5f
        private const val BRIGHT = 128.0
        private const val SPECIAL_SHIFT = 0.09f
        private const val PRESSED_SHIFT = 0.08f
        private const val STROKE_CONTRAST = 0.16f
        private const val TEXT_DARK = 0xFF1B1D21.toInt()
        private const val TEXT_LIGHT = 0xFFFFFFFF.toInt()

        val ALL = listOf(
            Theme("teal_saffron", hex("#2E6B59"), hex("#6FA995"), hex("#45474B"), hex("#13342A")),
            Theme("indigo_marigold", hex("#46529E"), hex("#8992D6"), hex("#52545C"), hex("#14172F")),
            Theme("slate_ochre", hex("#45474C"), hex("#7B7E86"), hex("#45474C"), hex("#1D1E20")),
            Theme("rosewood_sage", hex("#8C4A5E"), hex("#C99AA6"), hex("#E3E7DE"), hex("#F5F1EC")),
            Theme("cloudline_amber", hex("#5B7A9E"), hex("#B9CFE3"), hex("#E6E9EC"), hex("#F7F8FA")),
            Theme("chalk_rust", hex("#EDE7DE"), hex("#D6C7B4"), hex("#EDE7DE"), hex("#F8F5F0")),
            Theme("midnight_violet", hex("#5B3E8C"), hex("#A98FD1"), hex("#3D3752"), hex("#201533")),
            Theme("moss_basalt", hex("#38805C"), hex("#82C4A3"), hex("#4C5450"), hex("#133022")),
            Theme("fern_mist", hex("#519473"), hex("#A9D6C0"), hex("#E2EBE6"), hex("#F0F7F4")),
            Theme("honey_linen", hex("#947E51"), hex("#D6C7A9"), hex("#EBE8E2"), hex("#F7F5F0")),
        )

        fun selected(context: Context): Theme = ALL.firstOrNull { it.id == Prefs.theme(context) } ?: ALL[0]

        fun pressed(fill: Int): Int = shifted(fill, -PRESSED_SHIFT)

        private fun hex(text: String): Int = Color.parseColor(text)

        private fun value(color: Int): Float {
            val hsv = FloatArray(3)
            Color.colorToHSV(color, hsv)
            return hsv[2]
        }

        private fun shifted(color: Int, by: Float): Int {
            val hsv = FloatArray(3)
            Color.colorToHSV(color, hsv)
            hsv[2] = (hsv[2] + by).coerceIn(0f, 1f)
            return Color.HSVToColor(Color.alpha(color), hsv)
        }

        private fun stroke(background: Int, fill: Int): Int {
            val back = FloatArray(3)
            Color.colorToHSV(background, back)
            val gap = back[2] - value(fill)
            if (kotlin.math.abs(gap) >= STROKE_CONTRAST) {
                return background
            }
            val lighter = gap >= 0f
            var target = value(fill) + if (lighter) STROKE_CONTRAST else -STROKE_CONTRAST
            if (target !in 0f..1f) {
                target = value(fill) + if (lighter) -STROKE_CONTRAST else STROKE_CONTRAST
            }
            back[2] = target.coerceIn(0f, 1f)
            return Color.HSVToColor(Color.alpha(background), back)
        }
    }
}
