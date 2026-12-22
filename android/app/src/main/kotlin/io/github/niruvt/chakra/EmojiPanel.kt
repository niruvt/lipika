package io.github.niruvt.chakra

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.view.MotionEvent
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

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

    class Bar(val back: RectF?, val backspace: RectF?, val space: RectF?, val label: String)

    fun draw(canvas: Canvas, emoji: JSONObject, width: Float, height: Float, tabHeight: Float, bar: Bar, colors: IntArray) {
        header.clear()
        grid.clear()
        val labels = ArrayList<Pair<String, (Engine, Long) -> List<Action>>>()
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
        val tab = if (labels.isEmpty()) width else width / labels.size
        val current = if (showRecents) -1 else emoji.optInt("category", 0)
        val offset = if (recents.length() > 0) 1 else 0
        labels.forEachIndexed { i, (label, tap) ->
            val rect = RectF(i * tab, 0f, (i + 1) * tab, tabHeight)
            header.add(Cell(rect, label, tap))
            tabPaint.color = if (i - offset == current) colors[1] else colors[0]
            canvas.drawRect(rect, tabPaint)
            label(canvas, label, rect, colors[2], TAB_SIZE)
        }
        val cell = width / columns(width)
        val back = bar.back ?: RectF(0f, height - cell, cell * 2, height)
        val barTop = min(back.top, bar.backspace?.takeIf { overlaps(it, back) }?.top ?: back.top)
        tabPaint.color = colors[0]
        canvas.drawRect(0f, barTop, width, max(back.bottom, height), tabPaint)
        val erase = bar.backspace?.takeIf { overlaps(it, back) } ?: RectF(width - back.width(), back.top, width, back.bottom)
        val search = bar.space?.takeIf { overlaps(it, back) }
            ?: RectF(back.right, back.top, erase.left, back.bottom)
        val bottom = listOf(
            Cell(back, bar.label.ifEmpty { "ABC" }, act { e, _ -> e.closeEmoji() }),
            Cell(search, "🔍", act { e, _ -> e.emojiSearch(true) }),
            Cell(erase, "⌫", act { e, t -> e.backspace(t) }),
        )
        for (button in bottom) {
            header.add(button)
            tabPaint.color = colors[1]
            val inset = RectF(button.rect)
            inset.inset(BAR_GAP, BAR_GAP)
            canvas.drawRect(inset, tabPaint)
            label(canvas, button.text, button.rect, colors[2], BAR_SIZE)
        }
        val items: List<JSONObject> = if (showRecents) {
            (0 until recents.length()).map { JSONObject().put("text", recents.getString(it)).put("variants", JSONArray()) }
        } else {
            val list = emoji.optJSONArray("emojis") ?: JSONArray()
            (0 until list.length()).map { list.getJSONObject(it) }
        }
        val columns = columns(width)
        val rows = (items.size + columns - 1) / columns
        val maxScroll = max(0f, rows * cell - (barTop - tabHeight))
        scroll = scroll.coerceIn(0f, maxScroll)
        canvas.save()
        canvas.clipRect(0f, tabHeight, width, barTop)
        items.forEachIndexed { i, item ->
            val top = tabHeight + (i / columns) * cell - scroll
            if (top + cell < tabHeight || top > barTop) {
                return@forEachIndexed
            }
            val rect = RectF((i % columns) * cell, top, (i % columns + 1) * cell, top + cell)
            grid.add(rect to item)
            label(canvas, item.str("text"), rect, colors[2], TEXT_SIZE)
        }
        canvas.restore()
        if (popup.isNotEmpty()) {
            tabPaint.color = colors[1]
            val box = RectF(popup.first().rect)
            popup.forEach { box.union(it.rect) }
            canvas.drawRect(box, tabPaint)
            popup.forEach { label(canvas, it.text, it.rect, colors[2], TEXT_SIZE) }
        }
    }

    private fun columns(width: Float): Int {
        val target = CELL_DP * owner.resources.displayMetrics.density
        return max(MIN_COLUMNS, (width / target).roundToInt())
    }

    private fun overlaps(a: RectF, b: RectF): Boolean = a.top < b.bottom && b.top < a.bottom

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
        val pressed = grid.firstOrNull { it.second === item }?.first ?: return
        val all = listOf(item.str("text")) + (0 until variants.length()).map { variants.getString(it) }
        val width = owner.width.toFloat()
        val cell = pressed.width()
        val perRow = max(1, min(all.size, (width / cell).toInt()))
        val rows = (all.size + perRow - 1) / perRow
        val left = (pressed.centerX() - perRow * cell / 2f).coerceIn(0f, max(0f, width - perRow * cell))
        val top = max(0f, pressed.top - rows * cell)
        popup = ArrayList(all.mapIndexed { i, text ->
            val x = left + (i % perRow) * cell
            val y = top + (i / perRow) * cell
            Cell(RectF(x, y, x + cell, y + cell), text) { e, t -> e.pickEmoji(text, t) }
        })
        owner.invalidate()
    }

    private fun act(f: (Engine, Long) -> List<Action>): (Engine, Long) -> List<Action> = f

    private fun label(canvas: Canvas, text: String, rect: RectF, color: Int, size: Float) {
        textPaint.color = color
        textPaint.textSize = rect.height() * size
        val measured = textPaint.measureText(text)
        if (measured > rect.width() * TEXT_FILL) {
            textPaint.textSize *= rect.width() * TEXT_FILL / measured
        }
        val baseline = rect.centerY() - (textPaint.descent() + textPaint.ascent()) / 2f
        canvas.drawText(text, rect.centerX(), baseline, textPaint)
    }

    companion object {
        private const val CELL_DP = 44f
        private const val MIN_COLUMNS = 6
        private const val TAB_SIZE = 0.5f
        private const val BAR_SIZE = 0.4f
        private const val BAR_GAP = 2f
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
