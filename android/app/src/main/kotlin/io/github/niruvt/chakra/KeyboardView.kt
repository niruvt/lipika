package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.view.MotionEvent
import android.view.View
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.cos
import kotlin.math.min
import kotlin.math.sin

class DrawnKey(
    val id: String,
    val rect: RectF,
    val label: String,
    val special: Boolean,
    val appendArray: Boolean,
    val text: String,
)

@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val host: Host, private val hive: Hive) : View(context) {

    interface Host {
        val engine: Engine?
        val level: Int
        val suggestionsOn: Boolean
        fun apply(actions: List<Action>)
        fun report(error: Throwable)
    }

    private val layouts = HashMap<String, JSONObject>()
    private val wheelSent = HashSet<String>()
    private val geometrySent = HashSet<String>()
    private var keys: List<DrawnKey> = emptyList()
    private var state: JSONObject? = null
    private var gridHeight = 0f
    private var stripPointer = -1
    private var stripIndex = -1
    private val cells = ArrayList<RectF>()
    private var cellItems: List<StripItem> = emptyList()
    private val emojiPanel = EmojiPanel(this)

    private class StripItem(val label: String, val pick: ((Engine, Long) -> List<Action>)?)

    private val keyPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = KEY }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textAlign = Paint.Align.CENTER
    }
    private val wheelPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = WHEEL }
    private val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = BACKGROUND
        style = Paint.Style.STROKE
        strokeWidth = 2f
    }
    private val arcBounds = RectF()
    private val dividerPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = SPECIAL
        strokeWidth = 2f
    }

    private val trail = android.graphics.Path()
    private var trailPointer = -1
    private val trailPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = SPECIAL
        style = Paint.Style.STROKE
        strokeWidth = TRAIL_WIDTH
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    init {
        setBackgroundColor(BACKGROUND)
    }

    private val screenWidth: Float get() = resources.displayMetrics.widthPixels.toFloat()
    private val screenHeight: Float get() = resources.displayMetrics.heightPixels.toFloat()
    private val tablet: Boolean get() = resources.configuration.smallestScreenWidthDp >= TABLET_DP
    private var converting = false
    private val emoji: JSONObject? get() = state?.optJSONObject("emoji")
    private val searching: Boolean get() = emoji?.isNull("query") == false
    private val panelOpen: Boolean get() = emoji?.isNull("query") == true
    private val stripHeight: Float
        get() = if (host.suggestionsOn || converting || searching) screenHeight * STRIP else 0f

    fun reset() {
        layouts.clear()
        wheelSent.clear()
        geometrySent.clear()
        refresh()
    }

    fun refresh() {
        val engine = host.engine ?: return
        try {
            val current = engine.state()
            state = current
            val layoutId = current.getString("layout")
            val screen = current.getString("screen")
            val layout = layouts.getOrPut(layoutId) { engine.layout() }
            converting = !layout.isNull("conversion")
            place(layoutId, screen, layout)
            val viewWidth = currentWidth()
            val radius = hive.radius(tablet) * min(screenWidth, screenHeight)
            if (wheelSent.add(layoutId)) {
                host.apply(engine.setWheel(hive.startAngle, hive.perKeyAngles(layoutId)))
            }
            val tag = "$layoutId/$screen/${viewWidth.toInt()}/${host.level}"
            if (geometrySent.add(tag)) {
                val places = keys.map { KeyPlace(it.id, it.rect.left, it.rect.top, it.rect.width(), it.rect.height()) }
                host.apply(engine.setGeometry(screen, viewWidth, gridHeight, radius, places))
            }
        } catch (e: Exception) {
            host.report(e)
        }
        requestLayout()
        invalidate()
    }

    private fun place(layoutId: String, screen: String, layout: JSONObject) {
        val placement = hive.placement(layoutId)
        val screenKeys = layout.getJSONObject("screens").optJSONArray(screen) ?: JSONArray()
        if (placement == null) {
            keys = emptyList()
            gridHeight = 0f
            return
        }
        val symbols = screen == placement.symbolsScreen
        val grid = hive.grid(if (symbols) placement.symbolsGrid else placement.mainGrid, host.level)
        val bySlot = if (symbols) placement.symbols else placement.main
        val slotOfKey = HashMap<String, String>()
        bySlot.forEach { (slot, key) -> slotOfKey[key] = slot }
        val slots = grid?.slots?.associateBy { it.id } ?: emptyMap()
        val viewWidth = currentWidth()
        val height = screenHeight
        val top = stripHeight
        gridHeight = (grid?.height ?: 0f) * height + top
        val out = ArrayList<DrawnKey>()
        for (i in 0 until screenKeys.length()) {
            val key = screenKeys.getJSONObject(i)
            val id = key.getString("id")
            val source = key.str("source")
            if (key.str("action") == "emoji" && state?.optBoolean("emoji_enabled", true) == false) {
                continue
            }
            val slotId = slotOfKey[id] ?: slotOfKey[source] ?: continue
            val slot = slots[slotId] ?: continue
            val rect = RectF(slot.x * viewWidth, top + slot.y * height, (slot.x + slot.w) * viewWidth, top + (slot.y + slot.h) * height)
            out.add(drawn(id, rect, key))
        }
        keys = out
    }

    private fun drawn(id: String, rect: RectF, key: JSONObject): DrawnKey {
        val action = key.str("action")
        val text = key.str("text")
        val label = key.str("label")
        val shown = when {
            action.isNotEmpty() -> ACTION_GLYPHS[action] ?: ""
            label.isNotEmpty() -> label
            text.isNotEmpty() -> text
            !key.isNull("opens") -> SHIFT_GLYPH
            else -> id
        }
        val combining = key.optBoolean("combining", false)
        val array = key.optJSONObject("array")
        val append = array?.optString("mode") == "append"
        val special = action.isNotEmpty() || !key.isNull("opens")
        return DrawnKey(id, rect, if (combining) "◌$shown" else shown, special, append, text)
    }

    private fun currentWidth(): Float = if (width > 0) width.toFloat() else screenWidth

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val width = MeasureSpec.getSize(widthMeasureSpec)
        val height = if (gridHeight > 0f) gridHeight.toInt() else (screenHeight * FALLBACK_HEIGHT).toInt()
        setMeasuredDimension(width, height)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w != oldw) {
            post { refresh() }
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        val engine = host.engine ?: return false
        val t = event.eventTime
        if (panelOpen) {
            try {
                host.apply(emojiPanel.touch(event, engine))
                state = engine.state()
            } catch (e: CoreException) {
                host.report(e)
            }
            invalidate()
            return true
        }
        if (strip(event, engine, t)) {
            return true
        }
        try {
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                    val i = event.actionIndex
                    if (event.actionMasked == MotionEvent.ACTION_DOWN && Prefs.swipe(context)) {
                        trail.reset()
                        trail.moveTo(event.getX(i), event.getY(i))
                        trailPointer = event.getPointerId(i)
                    }
                    host.apply(engine.touch(EventKind.TOUCH_DOWN, event.getPointerId(i), event.getX(i), event.getY(i), t))
                }
                MotionEvent.ACTION_MOVE -> {
                    for (i in 0 until event.pointerCount) {
                        if (event.getPointerId(i) == trailPointer) {
                            trail.lineTo(event.getX(i), event.getY(i))
                        }
                        host.apply(engine.touch(EventKind.TOUCH_MOVE, event.getPointerId(i), event.getX(i), event.getY(i), t))
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                    val i = event.actionIndex
                    if (event.getPointerId(i) == trailPointer) {
                        trailPointer = -1
                        trail.reset()
                    }
                    host.apply(engine.touch(EventKind.TOUCH_UP, event.getPointerId(i), event.getX(i), event.getY(i), t))
                }
                MotionEvent.ACTION_CANCEL -> {
                    trailPointer = -1
                    trail.reset()
                    for (i in 0 until event.pointerCount) {
                        host.apply(engine.cancel(event.getPointerId(i), t))
                    }
                }
            }
        } catch (e: CoreException) {
            host.report(e)
        }
        state = try {
            engine.state()
        } catch (e: CoreException) {
            null
        }
        invalidate()
        return true
    }

    private fun strip(event: MotionEvent, engine: Engine, t: Long): Boolean {
        val i = event.actionIndex
        val down = event.actionMasked == MotionEvent.ACTION_DOWN || event.actionMasked == MotionEvent.ACTION_POINTER_DOWN
        if (down && event.getY(i) < stripHeight) {
            stripPointer = event.getPointerId(i)
            stripIndex = cells.indexOfFirst { event.getX(i) >= it.left && event.getX(i) < it.right }
            return true
        }
        if (stripPointer < 0 || event.getPointerId(i) != stripPointer) {
            return false
        }
        val up = event.actionMasked == MotionEvent.ACTION_UP || event.actionMasked == MotionEvent.ACTION_POINTER_UP
        val pick = cellItems.getOrNull(stripIndex)?.pick
        if (up && event.getY(i) < stripHeight && pick != null) {
            try {
                host.apply(pick(engine, t))
                state = engine.state()
            } catch (e: CoreException) {
                host.report(e)
            }
        }
        if (up || event.actionMasked == MotionEvent.ACTION_CANCEL) {
            stripPointer = -1
        }
        return true
    }

    private fun drawStrip(canvas: Canvas) {
        val height = stripHeight
        cells.clear()
        if (height <= 0f) {
            return
        }
        val items = stripItems()
        val total = currentWidth()
        val pad = height * CELL_PAD
        val minimum = total / MIN_CELLS_DIVISOR
        textPaint.textSize = height * LABEL_SIZE
        var x = 0f
        val shown = ArrayList<StripItem>()
        for (item in items) {
            val text = item.label
            val width = maxOf(minimum, textPaint.measureText(text) + 2 * pad)
            if (x + width > total && cells.isNotEmpty()) {
                break
            }
            val cell = RectF(x, 0f, minOf(x + width, total), height)
            cells.add(cell)
            shown.add(item)
            if (x > 0f) {
                canvas.drawLine(x, height * 0.2f, x, height * 0.8f, dividerPaint)
            }
            drawLabel(canvas, text, cell.centerX(), height / 2f, cell.width() - pad, height)
            x += width
        }
        cellItems = shown
    }

    private fun stripItems(): List<StripItem> {
        val open = emoji
        if (open != null && !open.isNull("query")) {
            val out = arrayListOf(
                StripItem("✕") { e, _ -> e.emojiSearch(false) },
                StripItem("🔍 " + open.str("query"), null),
            )
            val list = open.optJSONArray("emojis") ?: JSONArray()
            for (i in 0 until list.length()) {
                val text = list.getJSONObject(i).str("text")
                out.add(StripItem(text) { e, t -> e.pickEmoji(text, t) })
            }
            return out
        }
        val list = state?.optJSONArray("suggestions") ?: JSONArray()
        return (0 until list.length()).map { i ->
            StripItem(list.getJSONObject(i).str("text")) { e, t -> e.pickSuggestion(i, t) }
        }
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val open = emoji
        if (open != null && open.isNull("query")) {
            val colors = intArrayOf(SPECIAL, PRESSED, Color.WHITE)
            emojiPanel.draw(canvas, open, width.toFloat(), height.toFloat(), screenHeight * STRIP, colors)
            return
        }
        drawStrip(canvas)
        val pressed = state?.str("pressed") ?: ""
        val corner = resources.displayMetrics.density * CORNER_DP
        for (key in keys) {
            val inset = RectF(key.rect)
            inset.inset(GAP, GAP)
            keyPaint.color = when {
                key.id == pressed -> PRESSED
                key.special -> SPECIAL
                else -> KEY
            }
            canvas.drawRoundRect(inset, corner, corner, keyPaint)
            drawLabel(canvas, key.label, inset.centerX(), inset.centerY(), inset.width(), inset.height())
        }
        state?.optJSONObject("array")?.let { drawWheel(canvas, it) }
        if (trailPointer >= 0) {
            canvas.drawPath(trail, trailPaint)
        }
    }

    private fun drawLabel(canvas: Canvas, label: String, cx: Float, cy: Float, w: Float, h: Float) {
        if (label.isEmpty()) {
            return
        }
        textPaint.textSize = h * LABEL_SIZE
        val measured = textPaint.measureText(label)
        if (measured > w * LABEL_FILL) {
            textPaint.textSize *= w * LABEL_FILL / measured
        }
        val baseline = cy - (textPaint.descent() + textPaint.ascent()) / 2f
        canvas.drawText(label, cx, baseline, textPaint)
    }

    private fun drawWheel(canvas: Canvas, array: JSONObject) {
        val center = array.getJSONObject("center_px")
        val cx = center.getDouble("x").toFloat()
        val cy = center.getDouble("y").toFloat()
        val radius = hive.radius(tablet) * min(screenWidth, screenHeight)
        val key = keys.firstOrNull { it.id == array.getString("key") }
        val highlighted = if (array.isNull("highlighted")) -1 else array.getInt("highlighted")
        arcBounds.set(cx - radius, cy - radius, cx + radius, cy + radius)
        wheelPaint.color = WHEEL
        canvas.drawCircle(cx, cy, radius, wheelPaint)
        val elements = array.getJSONArray("elements")
        for (i in 0 until elements.length()) {
            val e = elements.getJSONObject(i)
            val from = e.getDouble("from_deg").toFloat()
            val to = e.getDouble("to_deg").toFloat()
            val text = e.getString("text")
            val first = e.getInt("first")
            val last = e.getInt("last")
            if (highlighted in first..last && text.isNotEmpty()) {
                wheelPaint.color = HIGHLIGHT
                canvas.drawArc(arcBounds, from - 90f, to - from, true, wheelPaint)
            }
            val edge = Math.toRadians(from.toDouble())
            canvas.drawLine(cx, cy, cx + radius * sin(edge).toFloat(), cy - radius * cos(edge).toFloat(), linePaint)
            if (text.isEmpty()) {
                continue
            }
            val shown = if (key != null && key.appendArray) key.text + text else text
            val mid = Math.toRadians(((from + to) / 2f).toDouble())
            val x = cx + radius * WHEEL_TEXT * sin(mid).toFloat()
            val y = cy - radius * WHEEL_TEXT * cos(mid).toFloat()
            drawLabel(canvas, shown, x, y, radius * 0.5f, radius * 0.4f)
        }
        wheelPaint.color = WHEEL_CENTER
        canvas.drawCircle(cx, cy, radius * WHEEL_INNER, wheelPaint)
        key?.let { drawLabel(canvas, it.label, cx, cy, radius * WHEEL_INNER * 1.6f, radius * WHEEL_INNER * 1.4f) }
    }

    companion object {
        private val BACKGROUND = Color.rgb(0x1E, 0x1E, 0x22)
        private val KEY = Color.rgb(0x3A, 0x3A, 0x42)
        private val SPECIAL = Color.rgb(0x2C, 0x2C, 0x33)
        private val PRESSED = Color.rgb(0x5C, 0x5C, 0x6A)
        private val WHEEL = Color.argb(0xF0, 0x26, 0x26, 0x2E)
        private val WHEEL_CENTER = Color.rgb(0x33, 0x33, 0x3D)
        private val HIGHLIGHT = Color.rgb(0x3F, 0x6F, 0xB5)
        private const val GAP = 2f
        private const val CORNER_DP = 4f
        private const val LABEL_SIZE = 0.45f
        private const val LABEL_FILL = 0.9f
        private const val WHEEL_TEXT = 0.68f
        private const val WHEEL_INNER = 0.22f
        private const val FALLBACK_HEIGHT = 0.4f
        private const val TABLET_DP = 600
        private const val STRIP = 0.05f
        private const val CELL_PAD = 0.4f
        private const val MIN_CELLS_DIVISOR = 6f
        private const val SHIFT_GLYPH = "⇧"
        private const val TRAIL_WIDTH = 8f
        private val ACTION_GLYPHS = mapOf(
            "backspace" to "⌫",
            "enter" to "↵",
            "space" to "",
            "next_layout" to "🌐",
            "next_input_method" to "⌨",
            "hide" to "▼",
            "emoji" to "😊",
        )
    }
}

fun JSONObject.str(name: String): String = if (isNull(name)) "" else optString(name, "")
