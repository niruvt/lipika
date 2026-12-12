package io.github.niruvt.chakra

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.view.MotionEvent
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.max

class EmojiPanel(private val owner: KeyboardView) {

    private class Cell(val rect: RectF, val text: String, val tap: (Engine, Long) -> List<Action>)

    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { textAlign = Paint.Align.CENTER }
    private val tabPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val header = ArrayList<Cell>()
    private val grid = ArrayList<Pair<RectF, JSONObject>>()
    private var popup = ArrayList<Cell>()
    private var showRecents = false
    private var scroll = 0f
    private var downX = 0f
    private var downY = 0f
    private var lastY = 0f
    private var scrolling = false
    private var longPressed = false
    private var pressedItem: JSONObject? = null
    private val longPress = Runnable { openVariants() }

    fun reset() {
        scroll = 0f
        popup.clear()
        showRecents = false
    }

    fun draw(canvas: Canvas, emoji: JSONObject, width: Float, height: Float, bar: Float, colors: IntArray) {
        header.clear()
        grid.clear()
        val labels = ArrayList<Pair<String, (Engine, Long) -> List<Action>>>()
        labels.add("ABC" to act { e, _ -> e.closeEmoji() })
        labels.add("🔍" to act { e, _ -> e.emojiSearch(true) })
        val recents = emoji.optJSONArray("recents") ?: JSONArray()
        if (recents.length() > 0) {
            labels.add(
                "🕘" to act { _, _ ->
                    showRecents = true
                    scroll = 0f
                    emptyList()
                },
            )
        }
        val categories = emoji.optJSONArray("categories") ?: JSONArray()
        for (i in 0 until categories.length()) {
            val name = categories.getString(i)
            labels.add((ICONS[name] ?: name.take(1)) to act { e, _ ->
                showRecents = false
                scroll = 0f
                e.emojiCategory(i)
            })
        }
        labels.add("⌫" to act { e, t -> e.backspace(t) })
        val tab = width / labels.size
        val current = if (showRecents) -1 else emoji.optInt("category", 0)
        labels.forEachIndexed { i, (label, tap) ->
            val rect = RectF(i * tab, 0f, (i + 1) * tab, bar)
            header.add(Cell(rect, label, tap))
            val category = i - 2 - (if (recents.length() > 0) 1 else 0)
            tabPaint.color = if (category == current) colors[1] else colors[0]
            canvas.drawRect(rect, tabPaint)
            label(canvas, label, rect, colors[2])
        }
        val items: List<JSONObject> = if (showRecents) {
            (0 until recents.length()).map { JSONObject().put("text", recents.getString(it)).put("variants", JSONArray()) }
        } else {
            val list = emoji.optJSONArray("emojis") ?: JSONArray()
            (0 until list.length()).map { list.getJSONObject(it) }
        }
        val cell = width / COLUMNS
        val rows = (items.size + COLUMNS - 1) / COLUMNS
        val maxScroll = max(0f, rows * cell - (height - bar))
        scroll = scroll.coerceIn(0f, maxScroll)
        canvas.save()
        canvas.clipRect(0f, bar, width, height)
        items.forEachIndexed { i, item ->
            val top = bar + (i / COLUMNS) * cell - scroll
            if (top + cell < bar || top > height) {
                return@forEachIndexed
            }
            val rect = RectF((i % COLUMNS) * cell, top, (i % COLUMNS + 1) * cell, top + cell)
            grid.add(rect to item)
            label(canvas, item.str("text"), rect, colors[2])
        }
        canvas.restore()
        if (popup.isNotEmpty()) {
            tabPaint.color = colors[1]
            val first = popup.first().rect
            canvas.drawRect(0f, first.top, width, first.bottom, tabPaint)
            popup.forEach { label(canvas, it.text, it.rect, colors[2]) }
        }
    }

    fun touch(event: MotionEvent, engine: Engine): List<Action> {
        val x = event.x
        val y = event.y
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                downX = x
                downY = y
                lastY = y
                scrolling = false
                longPressed = false
                pressedItem = grid.firstOrNull { it.first.contains(x, y) }?.second
                if (pressedItem != null && popup.isEmpty()) {
                    owner.postDelayed(longPress, LONG_PRESS_MS)
                }
            }
            MotionEvent.ACTION_MOVE -> {
                if (!scrolling && abs(y - downY) > SLOP * owner.resources.displayMetrics.density) {
                    scrolling = true
                    owner.removeCallbacks(longPress)
                }
                if (scrolling && popup.isEmpty()) {
                    scroll -= y - lastY
                    owner.invalidate()
                }
                lastY = y
            }
            MotionEvent.ACTION_UP -> {
                owner.removeCallbacks(longPress)
                if (scrolling || longPressed) {
                    return emptyList()
                }
                return tap(x, y, engine, event.eventTime)
            }
            MotionEvent.ACTION_CANCEL -> owner.removeCallbacks(longPress)
        }
        return emptyList()
    }

    private fun tap(x: Float, y: Float, engine: Engine, t: Long): List<Action> {
        if (popup.isNotEmpty()) {
            val chosen = popup.firstOrNull { it.rect.contains(x, y) }
            popup.clear()
            owner.invalidate()
            return chosen?.tap?.invoke(engine, t) ?: emptyList()
        }
        header.firstOrNull { it.rect.contains(x, y) }?.let {
            val out = it.tap(engine, t)
            owner.invalidate()
            return out
        }
        val item = grid.firstOrNull { it.first.contains(x, y) }?.second ?: return emptyList()
        return engine.pickEmoji(item.str("text"), t)
    }

    private fun openVariants() {
        val item = pressedItem ?: return
        val variants = item.optJSONArray("variants") ?: return
        if (variants.length() == 0) {
            return
        }
        longPressed = true
        val all = listOf(item.str("text")) + (0 until variants.length()).map { variants.getString(it) }
        val bar = header.firstOrNull()?.rect?.bottom ?: 0f
        val width = owner.width.toFloat()
        val cell = width / COLUMNS
        popup = ArrayList(all.mapIndexed { i, text ->
            val row = i / COLUMNS
            val rect = RectF((i % COLUMNS) * cell, bar + row * cell, (i % COLUMNS + 1) * cell, bar + (row + 1) * cell)
            Cell(rect, text) { e, t -> e.pickEmoji(text, t) }
        })
        owner.invalidate()
    }

    private fun act(f: (Engine, Long) -> List<Action>): (Engine, Long) -> List<Action> = f

    private fun label(canvas: Canvas, text: String, rect: RectF, color: Int) {
        textPaint.color = color
        textPaint.textSize = rect.height() * TEXT_SIZE
        val measured = textPaint.measureText(text)
        if (measured > rect.width() * TEXT_FILL) {
            textPaint.textSize *= rect.width() * TEXT_FILL / measured
        }
        val baseline = rect.centerY() - (textPaint.descent() + textPaint.ascent()) / 2f
        canvas.drawText(text, rect.centerX(), baseline, textPaint)
    }

    companion object {
        private const val COLUMNS = 8
        private const val LONG_PRESS_MS = 450L
        private const val SLOP = 8f
        private const val TEXT_SIZE = 0.6f
        private const val TEXT_FILL = 0.9f
        private val ICONS = mapOf(
            "Smileys & Emotion" to "😀",
            "People & Body" to "👋",
            "Animals & Nature" to "🐻",
            "Food & Drink" to "🍔",
            "Travel & Places" to "🚗",
            "Activities" to "⚽",
            "Objects" to "💡",
            "Symbols" to "🔣",
            "Flags" to "🏁",
        )
    }
}
