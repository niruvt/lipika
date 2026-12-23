package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.drawable.ColorDrawable
import android.os.Build
import android.os.SystemClock
import android.util.TypedValue
import android.view.ContextThemeWrapper
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import android.widget.ArrayAdapter
import android.widget.ListView
import android.widget.PopupWindow
import org.json.JSONArray
import org.json.JSONObject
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
        val layouts: List<LayoutInfo>
        fun apply(actions: List<Action>)
        fun emojiNeeded()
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
    private var latinScript = true
    private val emoji: JSONObject? get() = state?.optJSONObject("emoji")
    private val searching: Boolean get() = emoji?.isNull("query") == false
    private val panelOpen: Boolean get() = emoji?.isNull("query") == true
    private val stripHeight: Float
        get() = if (host.suggestionsOn || converting || searching) dp(STRIP_DP) else 0f

    private fun dp(value: Float): Float =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value, resources.displayMetrics)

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
            if (current.optJSONObject("emoji")?.optBoolean("loaded", true) == false) {
                host.emojiNeeded()
            }
            val layoutId = current.getString("layout")
            val screen = current.getString("screen")
            val layout = layouts.getOrPut(layoutId) { engine.layout() }
            converting = !layout.isNull("conversion")
            latinScript = layout.str("script") == "Latn"
            place(layoutId, screen, layout)
            val viewWidth = currentWidth()
            val radius = hive.radius(tablet) * min(screenWidth, screenHeight)
            if (wheelSent.add(layoutId)) {
                host.apply(engine.setWheel(hive.startAngle, hive.perKeyAngles(layoutId), hive.shareEmpty(layoutId)))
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
        val oneLayout = (state?.optInt("layout_count", 2) ?: 2) < 2
        for (i in 0 until screenKeys.length()) {
            val key = screenKeys.getJSONObject(i)
            val id = key.getString("id")
            val source = key.str("source")
            val action = key.str("action")
            if (action == "emoji" && state?.optBoolean("emoji_enabled", true) == false) {
                continue
            }
            if (oneLayout && (action == "next_layout" || action == "previous_layout")) {
                continue
            }
            val slotId = slotOfKey[id] ?: slotOfKey[source] ?: continue
            val slot = slots[slotId] ?: continue
            val rect = RectF(slot.x * viewWidth, top + slot.y * height, (slot.x + slot.w) * viewWidth, top + (slot.y + slot.h) * height)
            if (oneLayout && action == "space") {
                for (arrow in ARROW_SLOTS) {
                    val a = slots[arrow] ?: continue
                    rect.union(a.x * viewWidth, top + a.y * height, (a.x + a.w) * viewWidth, top + (a.y + a.h) * height)
                }
            }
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

    fun showLayoutMenu() {
        val shown = host.layouts
        val active = state?.str("layout") ?: ""
        val themed = ContextThemeWrapper(context, android.R.style.Theme_DeviceDefault_Light)
        val names = shown.map { it.name } + context.getString(R.string.other_keyboards)
        val list = ListView(themed)
        list.choiceMode = ListView.CHOICE_MODE_SINGLE
        list.adapter = ArrayAdapter(themed, android.R.layout.simple_list_item_single_choice, names)
        val checked = shown.indexOfFirst { it.id == active }
        if (checked >= 0) {
            list.setItemChecked(checked, true)
        }
        val menuWidth = min(width * MENU_WIDTH, dp(MENU_MAX_DP)).toInt()
        list.measure(
            MeasureSpec.makeMeasureSpec(menuWidth, MeasureSpec.EXACTLY),
            MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED),
        )
        val rows = list.measuredHeight * names.size + list.dividerHeight * (names.size - 1)
        val menuHeight = min(rows, (screenHeight * MENU_MAX_HEIGHT).toInt())
        val popup = PopupWindow(list, menuWidth, menuHeight, false)
        popup.setBackgroundDrawable(ColorDrawable(Color.WHITE))
        popup.isOutsideTouchable = true
        popup.elevation = dp(MENU_ELEVATION_DP)
        list.setOnItemClickListener { _, _, position, _ ->
            popup.dismiss()
            val chosen = shown.getOrNull(position)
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
        }
        val origin = IntArray(2)
        getLocationOnScreen(origin)
        val x = origin[0] + (width - menuWidth) / 2
        val keyboardHeight = if (gridHeight > 0f) gridHeight else height.toFloat()
        val y = origin[1] + (keyboardHeight * MENU_CENTRE - menuHeight / 2f).toInt()
        runCatching { popup.showAtLocation(this, Gravity.NO_GRAVITY, x, y) }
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
        val pad = dp(CELL_PAD_DP)
        val minimum = total / MIN_CELLS_DIVISOR
        val stripText = TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_SP,
            if (latinScript) STRIP_SP else STRIP_INDIC_SP,
            resources.displayMetrics,
        )
        textPaint.textSize = stripText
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
            drawLabel(canvas, text, cell.centerX(), height / 2f, cell.width() - pad, stripText)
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
        val picks = (0 until list.length()).map { i ->
            StripItem(list.getJSONObject(i).str("text")) { e, t -> e.pickSuggestion(i, t) }
        }
        if (state?.optJSONObject("conversion") == null) {
            return picks
        }
        val arrows = listOf(
            StripItem("◂") { e, _ -> e.conversionFocus(false) },
            StripItem("▸") { e, _ -> e.conversionFocus(true) },
            StripItem("⇤") { e, _ -> e.conversionResize(false) },
            StripItem("⇥") { e, _ -> e.conversionResize(true) },
        )
        return arrows + picks
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val open = emoji
        if (open != null && open.isNull("query")) {
            val colors = intArrayOf(theme.special, Theme.pressed(theme.special), theme.textOn(theme.special))
            val bar = EmojiPanel.Bar(
                keys.firstOrNull { it.action == "emoji" }?.rect,
                keys.firstOrNull { it.action == "backspace" }?.rect,
                keys.firstOrNull { it.action == "space" }?.rect,
                host.layouts.firstOrNull { it.id == state?.str("layout") }?.shortName ?: "",
            )
            emojiPanel.draw(canvas, open, width.toFloat(), (height - bottomInset).toFloat(), dp(STRIP_DP), bar, colors)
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
            val bigIcon = key.action == "emoji" || key.action == "enter"
            textPaint.isFakeBoldText = bigIcon
            drawKeyLabel(canvas, key.label, edge, if (bigIcon) BIG_ICON else 1f)
            textPaint.isFakeBoldText = false
        }
        if (trailPointer >= 0) {
            canvas.drawPath(trail, trailPaint)
        }
    }

    private fun drawLabel(canvas: Canvas, label: String, cx: Float, cy: Float, w: Float, size: Float) {
        if (label.isEmpty()) {
            return
        }
        textPaint.textSize = size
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

    private fun drawKeyLabel(canvas: Canvas, label: String, rect: RectF, scale: Float = 1f) {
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
        textPaint.textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, sp, resources.displayMetrics) * scale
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
        private const val LABEL_FILL = 0.9f
        private const val FALLBACK_HEIGHT = 0.4f
        private const val TABLET_DP = 600
        private const val STRIP_DP = 40f
        private const val STRIP_SP = 16f
        private const val STRIP_INDIC_SP = 17f
        private const val CELL_PAD_DP = 10f
        private const val MIN_CELLS_DIVISOR = 8f
        private const val BIG_ICON = 1.22f
        private const val MENU_WIDTH = 0.7f
        private const val MENU_MAX_DP = 320f
        private const val MENU_MAX_HEIGHT = 0.6f
        private const val MENU_CENTRE = 0.42f
        private const val MENU_ELEVATION_DP = 8f
        private val ARROW_SLOTS = listOf("@string/previous_layout", "@string/next_layout")
        private const val SHIFT_GLYPH = "⇧"
        private const val TRAIL_WIDTH = 8f
        private val ACTION_GLYPHS = mapOf(
            "backspace" to "⌫",
            "enter" to "↵",
            "space" to "",
            "next_layout" to "▸",
            "previous_layout" to "◂",
            "next_input_method" to "⌨",
            "hide" to "▼",
            "emoji" to "☺\uFE0E",
        )
    }
}

fun JSONObject.str(name: String): String = if (isNull(name)) "" else optString(name, "")
