package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.view.Gravity
import android.view.View
import android.widget.PopupWindow
import org.json.JSONObject
import kotlin.math.cos
import kotlin.math.sin

class Wheel(
    val array: JSONObject,
    val centerX: Float,
    val centerY: Float,
    val radius: Float,
    val label: String,
    val prefix: String,
)

@SuppressLint("ViewConstructor")
class WheelPopup(context: Context, private val anchor: View) : View(context) {

    private val window = PopupWindow(this).apply {
        isTouchable = false
        isClippingEnabled = false
        setBackgroundDrawable(null)
    }
    private var wheel: Wheel? = null
    private var above = 0
    private var theme = Theme.selected(context)
    private val bounds = RectF()
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val text = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }

    fun setTheme(selected: Theme) {
        theme = selected
        invalidate()
    }

    fun show(shown: Wheel) {
        wheel = shown
        val origin = IntArray(2)
        anchor.getLocationOnScreen(origin)
        above = origin[1]
        val width = anchor.width
        val height = above + anchor.height
        if (window.isShowing) {
            window.update(origin[0], 0, width, height)
        } else {
            window.width = width
            window.height = height
            runCatching { window.showAtLocation(anchor, Gravity.NO_GRAVITY, origin[0], 0) }
        }
        invalidate()
    }

    fun hide() {
        wheel = null
        if (window.isShowing) {
            window.dismiss()
        }
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val shown = wheel ?: return
        val anchorAt = IntArray(2)
        val selfAt = IntArray(2)
        anchor.getLocationOnScreen(anchorAt)
        getLocationOnScreen(selfAt)
        val cx = shown.centerX + anchorAt[0] - selfAt[0]
        val cy = shown.centerY + anchorAt[1] - selfAt[1]
        val r = shown.radius
        val array = shown.array
        val highlighted = if (array.isNull("highlighted")) -1 else array.getInt("highlighted")
        fill.color = DIVIDER
        canvas.drawCircle(cx, cy, r, fill)
        bounds.set(cx - r, cy - r, cx + r, cy + r)
        val elements = array.getJSONArray("elements")
        for (i in 0 until elements.length()) {
            val e = elements.getJSONObject(i)
            val from = e.getDouble("from_deg").toFloat()
            val to = e.getDouble("to_deg").toFloat()
            val lit = highlighted in e.getInt("first")..e.getInt("last") && e.getString("text").isNotEmpty()
            fill.color = if (lit) theme.primaryLight else theme.primary
            canvas.drawArc(bounds, from - 90f, to - from - GAP_DEG, true, fill)
        }
        for (i in 0 until elements.length()) {
            val e = elements.getJSONObject(i)
            val label = e.getString("text")
            if (label.isEmpty()) {
                continue
            }
            val from = e.getDouble("from_deg").toFloat()
            val to = e.getDouble("to_deg").toFloat()
            val lit = highlighted in e.getInt("first")..e.getInt("last")
            val mid = Math.toRadians(((from + to) / 2f).toDouble())
            val x = cx + r * TEXT_RADIUS * sin(mid).toFloat()
            val y = cy - r * TEXT_RADIUS * cos(mid).toFloat()
            val room = 2f * r * TEXT_RADIUS * sin(Math.toRadians((to - from) / 2.0)).toFloat() * LABEL_MARGIN
            text.color = theme.textOn(if (lit) theme.primaryLight else theme.primary)
            draw(canvas, shown.prefix + label, x, y, r * ARC_TEXT, room)
        }
        fill.color = INNER
        canvas.drawCircle(cx, cy, r * INNER_RADIUS, fill)
        text.color = INNER_TEXT
        draw(canvas, shown.label, cx, cy, r * INNER_TEXT_SIZE, 2f * r * INNER_RADIUS * LABEL_MARGIN)
    }

    private fun draw(canvas: Canvas, label: String, x: Float, y: Float, size: Float, room: Float) {
        if (label.isEmpty()) {
            return
        }
        text.textSize = size
        val measured = text.measureText(label)
        if (measured > room && measured > 0f) {
            text.textSize = size * room / measured
        }
        canvas.drawText(label, x, y - (text.descent() + text.ascent()) / 2f, text)
    }

    companion object {
        private val DIVIDER = Color.rgb(200, 200, 200)
        private val INNER = Color.WHITE
        private val INNER_TEXT = Color.BLACK
        private const val GAP_DEG = 1f
        private const val INNER_RADIUS = 0.18f
        private const val ARC_TEXT = 0.15f
        private const val INNER_TEXT_SIZE = 0.20f
        private const val TEXT_RADIUS = 0.35f
        private const val LABEL_MARGIN = 0.85f
    }
}
