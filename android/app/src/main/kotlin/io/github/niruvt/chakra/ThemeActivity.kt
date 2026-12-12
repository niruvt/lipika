package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.widget.GridLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class ThemeActivity : Activity() {

    private val density: Float get() = resources.displayMetrics.density
    private val tiles = ArrayList<View>()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        title = getString(R.string.color_theme)
        val grid = GridLayout(this).apply {
            columnCount = COLUMNS
            useDefaultMargins = false
        }
        for (theme in Theme.ALL) {
            val tile = Swatch(this, theme).apply {
                contentDescription = theme.id.replace('_', ' ')
                val pad = dp(RING_PADDING_DP)
                setPadding(pad, pad, pad, pad)
                setOnClickListener {
                    Prefs.setTheme(this@ThemeActivity, theme.id)
                    mark()
                }
            }
            val size = dp(TILE_DP)
            val margin = dp(MARGIN_DP)
            grid.addView(tile, GridLayout.LayoutParams().apply {
                width = size
                height = size
                setMargins(margin, margin, margin, margin)
            })
            tiles.add(tile)
        }
        mark()
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER_HORIZONTAL
            val pad = dp(MARGIN_DP)
            setPadding(pad, pad, pad, pad)
            addView(TextView(context).apply { setText(R.string.color_theme_hint) })
            addView(grid)
        }
        setContentView(ScrollView(this).apply { addView(column) })
    }

    private fun mark() {
        val chosen = Theme.selected(this)
        for ((i, tile) in tiles.withIndex()) {
            val selected = Theme.ALL[i].id == chosen.id
            tile.background = if (!selected) {
                null
            } else {
                GradientDrawable().apply {
                    setColor(Color.TRANSPARENT)
                    setStroke(dp(RING_DP), chosen.primary)
                    cornerRadius = dp(CORNER_DP + RING_PADDING_DP).toFloat()
                }
            }
            tile.isSelected = selected
        }
    }

    private fun dp(value: Float): Int = (density * value).toInt()

    @SuppressLint("ViewConstructor")
    private class Swatch(context: Context, private val theme: Theme) : View(context) {
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        private val box = RectF()

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            val corner = resources.displayMetrics.density * CORNER_DP
            box.set(paddingLeft.toFloat(), paddingTop.toFloat(), (width - paddingRight).toFloat(), (height - paddingBottom).toFloat())
            paint.color = theme.background
            canvas.drawRoundRect(box, corner, corner, paint)
            val keyHeight = box.height() * KEY_SHARE
            paint.color = theme.neutral
            canvas.drawRect(box.left + corner, box.bottom - keyHeight - corner / 2f, box.centerX() - corner / 4f, box.bottom - corner / 2f, paint)
            paint.color = theme.special
            canvas.drawRect(box.centerX() + corner / 4f, box.bottom - keyHeight - corner / 2f, box.right - corner, box.bottom - corner / 2f, paint)
            val r = box.width() * WHEEL_SHARE
            val cx = box.centerX()
            val cy = box.top + r + corner
            paint.color = theme.primary
            canvas.drawCircle(cx, cy, r, paint)
            paint.color = theme.primaryLight
            canvas.drawArc(RectF(cx - r, cy - r, cx + r, cy + r), -90f - QUARTER / 2f, QUARTER, true, paint)
            paint.color = Color.WHITE
            canvas.drawCircle(cx, cy, r * INNER, paint)
        }
    }

    companion object {
        private const val COLUMNS = 3
        private const val TILE_DP = 72f
        private const val MARGIN_DP = 12f
        private const val CORNER_DP = 10f
        private const val RING_DP = 3f
        private const val RING_PADDING_DP = 5f
        private const val KEY_SHARE = 0.22f
        private const val WHEEL_SHARE = 0.24f
        private const val QUARTER = 60f
        private const val INNER = 0.3f
    }
}
