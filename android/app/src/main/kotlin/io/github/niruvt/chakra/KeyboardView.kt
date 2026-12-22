package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.PointF
import android.graphics.RectF
import android.os.Build
import android.os.SystemClock
import android.util.TypedValue
import android.view.ContextThemeWrapper
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.WindowInsets
import android.widget.PopupMenu
import org.json.JSONArray
import org.json.JSONObject
import kotlin.math.hypot
import kotlin.math.min

data class DrawnKey(
    val id: String,
    val rect: RectF,
    val label: String,
    val special: Boolean,
    val appendArray: Boolean,
    val text: String,
    val action: String,
    val lead: String = "",
)

@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val host: Host, private val hive: Hive) : View(context) {

    interface Host {
        val engine: Engine?
        val level: Int
        val suggestionsOn: Boolean
        fun apply(actions: List<Action>)
        fun report(error: Throwable)
        fun pickInputMethod()
    }

    private val layouts = HashMap<String, JSONObject>()
    private val wheelSent = HashSet<String>()
    private val geometrySent = HashMap<String, String>()
    private var sentTop = Int.MIN_VALUE
    private var shownPreview = ""
    private var bottomInset = 0
    private var keys: List<DrawnKey> = emptyList()
    private var state: JSONObject? = null
    private var gridHeight = 0f
    private var stripPointer = -1
    private var stripIndex = -1
    private val cells = ArrayList<RectF>()
    private var cellItems: List<StripItem> = emptyList()
    private val emojiPanel = EmojiPanel(this)

    private class StripItem(val label: String, val pick: ((Engine, Long) -> List<Action>)?)

    private var theme = Theme.selected(context)
    private val wheel = WheelPopup(context, this)
    private var wheelSince = 0L
    private val showWheel = Runnable { updateWheel() }
    private var spacePointer = -1
    private var spaceDown = PointF()
    private val spaceLongPress = Runnable { pickInputMethod() }
    private val keyPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val strokePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = resources.displayMetrics.density * STROKE_DP
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.WHITE
        textAlign = Paint.Align.CENTER
    }
    private val dividerPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        strokeWidth = 2f
    }

    private val trail = android.graphics.Path()
    private var trailPointer = -1
    private val trailPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = TRAIL_WIDTH
        strokeCap = Paint.Cap.ROUND
        strokeJoin = Paint.Join.ROUND
    }

    init {
        applyTheme()
    }

    private fun applyTheme() {
        theme = Theme.selected(context)
        setBackgroundColor(theme.background)
        dividerPaint.color = theme.special
        trailPaint.color = theme.primaryLight
        wheel.setTheme(theme)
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
        applyTheme()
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
            val origin = IntArray(2)
            getLocationOnScreen(origin)
            val above = origin[1].toFloat()
            sentTop = origin[1]
            val tag = "${viewWidth.toInt()}/${gridHeight.toInt()}/${host.level}/${above.toInt()}"
            if (geometrySent.put("$layoutId/$screen", tag) != tag) {
                val places = keys.map { KeyPlace(it.id, it.rect.left, it.rect.top, it.rect.width(), it.rect.height()) }
                val spill = radius * hive.overflow
                val area = RectF(-spill, -above, viewWidth + spill, gridHeight + spill)
                host.apply(engine.setGeometry(screen, area, viewWidth, gridHeight, radius, places))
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
        val preview = state?.optJSONObject("preview")
        shownPreview = preview?.toString() ?: ""
        val previewPrefix = preview?.str("prefix") ?: ""
        val previewKeys = HashSet<String>()
        preview?.optJSONArray("keys")?.let { list -> for (k in 0 until list.length()) previewKeys.add(list.getString(k)) }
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
            val drawnKey = drawn(id, rect, key)
            val previewed = previewPrefix.isNotEmpty() && drawnKey.text in previewKeys
            out.add(if (previewed) drawnKey.copy(label = previewPrefix + drawnKey.text, lead = previewPrefix) else drawnKey)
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
        return DrawnKey(id, rect, if (combining) "◌$shown" else shown, special, append, text, action)
    }

    private fun currentWidth(): Float = if (width > 0) width.toFloat() else screenWidth

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        val width = MeasureSpec.getSize(widthMeasureSpec)
        val height = if (gridHeight > 0f) gridHeight.toInt() else (screenHeight * FALLBACK_HEIGHT).toInt()
        setMeasuredDimension(width, height + bottomInset)
    }

    override fun onApplyWindowInsets(insets: WindowInsets): WindowInsets {
        val bottom = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val bars = insets.getInsets(WindowInsets.Type.navigationBars() or WindowInsets.Type.tappableElement())
            bars.bottom
        } else {
            @Suppress("DEPRECATION")
            insets.systemWindowInsetBottom
        }
        if (bottom != bottomInset) {
            bottomInset = bottom
            requestLayout()
        }
        return super.onApplyWindowInsets(insets)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (w != oldw || h != oldh) {
            post { refresh() }
        }
    }

    override fun onDetachedFromWindow() {
        removeCallbacks(showWheel)
        removeCallbacks(spaceLongPress)
        wheel.hide()
        super.onDetachedFromWindow()
    }

    private fun updateWheel() {
        removeCallbacks(showWheel)
        val array = state?.optJSONObject("array")
        if (array == null) {
            wheelSince = 0L
            wheel.hide()
            return
        }
        val now = SystemClock.uptimeMillis()
        if (wheelSince == 0L) {
            wheelSince = now
        }
        val wait = wheelSince + Prefs.chakraDelay(context) - now
        if (wait > 0) {
            postDelayed(showWheel, wait)
            return
        }
        val center = array.getJSONObject("center_px")
        val key = keys.firstOrNull { it.id == array.getString("key") }
        val radius = hive.radius(tablet) * min(screenWidth, screenHeight)
        val prefix = if (key != null && key.appendArray) key.lead + key.text else ""
        val shown = Wheel(
            array,
            center.getDouble("x").toFloat(),
            center.getDouble("y").toFloat(),
            radius,
            key?.label ?: "",
            prefix,
        )
        wheel.show(shown)
    }

    private fun watchSpace(event: MotionEvent) {
        val i = event.actionIndex
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN, MotionEvent.ACTION_POINTER_DOWN -> {
                val x = event.getX(i)
                val y = event.getY(i)
                if (spacePointer < 0 && keys.any { it.action == "space" && it.rect.contains(x, y) }) {
                    spacePointer = event.getPointerId(i)
                    spaceDown = PointF(x, y)
                    postDelayed(spaceLongPress, ViewConfiguration.getLongPressTimeout().toLong())
                }
            }
            MotionEvent.ACTION_MOVE -> {
                val k = event.findPointerIndex(spacePointer)
                val slop = ViewConfiguration.get(context).scaledTouchSlop
                if (k >= 0 && hypot(event.getX(k) - spaceDown.x, event.getY(k) - spaceDown.y) > slop) {
                    endSpace()
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_POINTER_UP -> {
                if (event.getPointerId(i) == spacePointer) {
                    endSpace()
                }
            }
            MotionEvent.ACTION_CANCEL -> endSpace()
        }
    }

    private fun endSpace() {
        spacePointer = -1
        removeCallbacks(spaceLongPress)
    }

    private fun pickInputMethod() {
        val pointer = spacePointer
        endSpace()
        val engine = host.engine ?: return
        try {
            host.apply(engine.cancel(pointer, SystemClock.uptimeMillis()))
            state = engine.state()
        } catch (e: CoreException) {
            host.report(e)
        }
        spaceCancelled = pointer
        invalidate()
        showLayoutMenu()
    }

    private fun showLayoutMenu() {
        val all = runCatching { Prefs.layouts(context) }.getOrDefault(emptyList())
        val enabled = Prefs.enabled(context, all)
        val shown = Prefs.ordered(context, all).filter { it.id in enabled }
        val active = state?.str("layout") ?: ""
        val themed = ContextThemeWrapper(context, android.R.style.Theme_DeviceDefault_Light)
        val menu = PopupMenu(themed, this, Gravity.CENTER_HORIZONTAL)
        shown.forEachIndexed { i, layout ->
            val item = menu.menu.add(0, i, i, layout.name)
            item.isCheckable = true
            item.isChecked = layout.id == active
        }
        menu.menu.add(0, shown.size, shown.size, context.getString(R.string.other_keyboards))
        menu.setOnMenuItemClickListener { item ->
            val chosen = shown.getOrNull(item.itemId)
            if (chosen == null) {
                host.pickInputMethod()
            } else {
                val engine = host.engine
                if (engine != null) {
                    try {
                        host.apply(engine.selectLayout(chosen.id))
                    } catch (e: CoreException) {
                        host.report(e)
                    }
                }
            }
            true
        }
        runCatching { menu.show() }
    }

    private var spaceCancelled = -1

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
        if (choices().isNotEmpty()) {
            if (event.actionMasked == MotionEvent.ACTION_UP) {
                val picked = choiceCells().firstOrNull { it.first.contains(event.x, event.y) }
                try {
                    picked?.second?.invoke(engine, t)?.let { host.apply(it) }
                    state = engine.state()
                } catch (e: CoreException) {
                    host.report(e)
                }
                invalidate()
            }
            return true
        }
        if (strip(event, engine, t)) {
            return true
        }
        if (event.actionMasked == MotionEvent.ACTION_DOWN) {
            val origin = IntArray(2)
            getLocationOnScreen(origin)
            if (origin[1] != sentTop) {
                refresh()
            }
        }
        watchSpace(event)
        val lifted = event.actionMasked == MotionEvent.ACTION_UP || event.actionMasked == MotionEvent.ACTION_POINTER_UP
        if (spaceCancelled >= 0 && event.getPointerId(event.actionIndex) == spaceCancelled) {
            if (lifted || event.actionMasked == MotionEvent.ACTION_CANCEL) {
                spaceCancelled = -1
            }
            if (lifted) {
                return true
            }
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
        val preview = state?.optJSONObject("preview")?.toString() ?: ""
        if (preview != shownPreview) {
            refresh()
        }
        updateWheel()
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
        textPaint.color = theme.textOn(theme.background)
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
        if (choices().isNotEmpty()) {
            return emptyList()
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
            val colors = intArrayOf(theme.special, Theme.pressed(theme.special), theme.textOn(theme.special))
            emojiPanel.draw(canvas, open, width.toFloat(), (height - bottomInset).toFloat(), screenHeight * STRIP, colors)
            return
        }
        drawStrip(canvas)
        if (choices().isNotEmpty()) {
            drawChoices(canvas)
            return
        }
        val pressed = state?.str("pressed") ?: ""
        val half = strokePaint.strokeWidth / 2f
        for (key in keys) {
            val base = if (key.special) theme.special else theme.neutral
            val fill = if (key.id == pressed) Theme.pressed(base) else base
            keyPaint.color = fill
            canvas.drawRect(key.rect, keyPaint)
            strokePaint.color = if (key.special) theme.specialStroke else theme.keyStroke
            val edge = RectF(key.rect)
            edge.inset(half, half)
            canvas.drawRect(edge, strokePaint)
            textPaint.color = if (key.action.isNotEmpty()) theme.textOn(theme.neutral) else theme.textOn(fill)
            drawKeyLabel(canvas, key.label, edge)
        }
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

    private fun choices(): List<Pair<Int, String>> {
        val list = state?.optJSONArray("suggestions") ?: return emptyList()
        return (0 until list.length())
            .map { list.getJSONObject(it) }
            .withIndex()
            .filter { it.value.str("kind") == "delete_choice" }
            .map { it.index to it.value.str("text") }
    }

    private fun choiceCells(): List<Triple<RectF, (Engine, Long) -> List<Action>, String>> {
        val items = ArrayList<Pair<String, (Engine, Long) -> List<Action>>>()
        for ((index, text) in choices()) {
            items.add(text to { e: Engine, t: Long -> e.pickSuggestion(index, t) })
        }
        val rows = (items.size + CHOICE_COLUMNS - 1) / CHOICE_COLUMNS + 1
        val top = stripHeight
        val cellWidth = width.toFloat() / CHOICE_COLUMNS
        val cellHeight = (height - bottomInset - top) / rows
        val cells = ArrayList<Triple<RectF, (Engine, Long) -> List<Action>, String>>()
        for ((i, item) in items.withIndex()) {
            val x = (i % CHOICE_COLUMNS) * cellWidth
            val y = top + (i / CHOICE_COLUMNS) * cellHeight
            cells.add(Triple(RectF(x, y, x + cellWidth, y + cellHeight), item.second, item.first))
        }
        val last = top + (rows - 1) * cellHeight
        val half = width / 2f
        cells.add(Triple(RectF(0f, last, half, last + cellHeight), { e: Engine, t: Long -> e.backspace(t) }, BACKSPACE))
        cells.add(Triple(RectF(half, last, width.toFloat(), last + cellHeight), { e: Engine, t: Long -> e.dismiss(t) }, context.getString(R.string.keep)))
        return cells
    }

    private fun drawChoices(canvas: Canvas) {
        val half = strokePaint.strokeWidth / 2f
        for ((i, cell) in choiceCells().withIndex()) {
            val action = i >= choices().size
            val fill = if (action) theme.special else theme.neutral
            keyPaint.color = fill
            canvas.drawRect(cell.first, keyPaint)
            strokePaint.color = if (action) theme.specialStroke else theme.keyStroke
            val edge = RectF(cell.first)
            edge.inset(half, half)
            canvas.drawRect(edge, strokePaint)
            textPaint.color = theme.textOn(fill)
            drawKeyLabel(canvas, cell.third, edge)
        }
    }

    private fun drawKeyLabel(canvas: Canvas, label: String, rect: RectF) {
        if (label.isEmpty()) {
            return
        }
        val portraitTablet = tablet && screenHeight > screenWidth
        val single = label.codePointCount(0, label.length) <= 1
        val sp = when {
            portraitTablet && single -> TABLET_KEY_SP
            portraitTablet -> TABLET_LABEL_SP
            single -> KEY_SP
            else -> LABEL_SP
        }
        textPaint.textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, sp, resources.displayMetrics)
        val room = rect.width() * LABEL_FILL
        val measured = textPaint.measureText(label)
        if (measured > room) {
            textPaint.textSize *= room / measured
        }
        val baseline = rect.centerY() - (textPaint.descent() + textPaint.ascent()) / 2f
        canvas.drawText(label, rect.centerX(), baseline, textPaint)
    }

    companion object {
        private const val STROKE_DP = 1.5f
        private const val CHOICE_COLUMNS = 3
        private const val BACKSPACE = "⌫"
        private const val KEY_SP = 24f
        private const val LABEL_SP = 21f
        private const val TABLET_KEY_SP = 21f
        private const val TABLET_LABEL_SP = 18f
        private const val LABEL_SIZE = 0.45f
        private const val LABEL_FILL = 0.9f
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
            "emoji" to "☺\uFE0E",
        )
    }
}

fun JSONObject.str(name: String): String = if (isNull(name)) "" else optString(name, "")
