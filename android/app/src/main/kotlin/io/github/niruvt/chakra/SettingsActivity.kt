package io.github.niruvt.chakra

import android.annotation.SuppressLint
import android.app.Activity
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.DocumentsContract
import android.provider.Settings
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView

class SettingsActivity : Activity() {

    private val density: Float get() = resources.displayMetrics.density
    private lateinit var palette: Theme
    private lateinit var scroll: ScrollView

    override fun onResume() {
        super.onResume()
        build()
    }

    private fun build() {
        palette = Theme.selected(this)
        val pad = dp(PADDING_DP)
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
        }
        column.addView(filled(R.string.enable_keyboard) { startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)) })
        column.addView(filled(R.string.choose_keyboard) {
            val manager = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
            manager.showInputMethodPicker()
        })

        val packs = Packs.installed(this)
        if (packs.isEmpty()) {
            column.addView(filled(R.string.add_your_language) { openPackPage() })
        }
        val all = runCatching { Prefs.layouts(this) }.getOrDefault(emptyList())
        column.addView(card(R.string.layouts, listOf(hint(R.string.layouts_hint), orderList(all))))
        column.addView(card(R.string.language_packs, packRows(packs)))

        column.addView(card(R.string.typing, listOf(
            flag(R.string.suggestions, Prefs.SUGGESTIONS_FLAG, Prefs.suggestions(this)),
            flag(R.string.swipe, Prefs.SWIPE_FLAG, Prefs.swipe(this)),
            flag(R.string.learning, Prefs.LEARNING_FLAG, Prefs.learning(this)),
            quickChoice(),
            outlined(R.string.forget_learning) { button ->
                UserKey.forget(this)
                Prefs.touch(this)
                button.text = getString(R.string.learning_forgotten)
            },
        )))

        column.addView(card(R.string.look, listOf(
            outlined(R.string.color_theme) { startActivity(Intent(this, ThemeActivity::class.java)) },
            label(R.string.keyboard_height),
            heightChoice(),
            delayChoice(),
        )))

        val version = Native.unicodeVersion().joinToString(".")
        column.addView(TextView(this).apply {
            text = getString(R.string.unicode_version, version)
            setPadding(0, pad, 0, 0)
            gravity = Gravity.CENTER
        })
        scroll = ScrollView(this).apply {
            setBackgroundColor(SURFACE)
            addView(column)
        }
        setContentView(scroll)
    }

    private fun card(title: Int, rows: List<View>): View = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        val inner = dp(PADDING_DP)
        setPadding(inner, inner, inner, inner)
        background = GradientDrawable().apply {
            setColor(CARD)
            cornerRadius = dp(CARD_CORNER_DP).toFloat()
        }
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = dp(PADDING_DP) }
        addView(TextView(context).apply {
            setText(title)
            textSize = TITLE_SP
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(accent())
        })
        rows.forEach { addView(it) }
    }

    private fun accent(): Int {
        val hsv = FloatArray(3)
        Color.colorToHSV(palette.primary, hsv)
        return if (hsv[2] > ACCENT_LIMIT) Color.DKGRAY else palette.primary
    }

    private fun filled(text: Int, onClick: () -> Unit): Button = Button(this).apply {
        setText(text)
        isAllCaps = false
        setTextColor(palette.textOn(accent()))
        background = GradientDrawable().apply {
            setColor(accent())
            cornerRadius = dp(PILL_DP).toFloat()
        }
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = dp(GAP_DP) }
        setOnClickListener { onClick() }
    }

    private fun outlined(text: Int, onClick: (Button) -> Unit): Button = Button(this).apply {
        setText(text)
        isAllCaps = false
        setTextColor(accent())
        background = GradientDrawable().apply {
            setColor(Color.TRANSPARENT)
            setStroke(dp(1f), accent())
            cornerRadius = dp(PILL_DP).toFloat()
        }
        layoutParams = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT,
        ).apply { topMargin = dp(GAP_DP) }
        setOnClickListener { onClick(this) }
    }

    private fun flag(text: Int, name: String, value: Boolean): View = Switch(this).apply {
        setText(text)
        isChecked = value
        minHeight = dp(ROW_DP)
        setOnCheckedChangeListener { _, checked -> Prefs.setFlag(this@SettingsActivity, name, checked) }
    }

    private fun label(text: Int): TextView = TextView(this).apply {
        setText(text)
        setPadding(0, dp(GAP_DP), 0, 0)
    }

    private fun hint(text: Int): TextView = TextView(this).apply {
        setText(text)
        textSize = HINT_SP
    }

    private fun heightChoice(): View {
        val hive = runCatching { Hive(Engine.tomlToJson(Prefs.asset(this, "shell/hive.toml"))) }.getOrNull()
        val levels = hive?.levels ?: 5
        val current = Prefs.level(this, hive?.defaultLevel ?: 2)
        val group = RadioGroup(this).apply { orientation = RadioGroup.HORIZONTAL }
        for (level in 1..levels) {
            group.addView(RadioButton(this).apply {
                id = level
                text = level.toString()
            })
        }
        group.check(current)
        group.setOnCheckedChangeListener { _, checked -> Prefs.setLevel(this, checked) }
        return group
    }

    private fun delayChoice(): View {
        val shown = TextView(this)
        fun show(ms: Int) {
            shown.text = getString(R.string.chakra_delay, ms)
        }
        show(Prefs.chakraDelay(this))
        val bar = SeekBar(this).apply {
            max = MAX_DELAY_MS / DELAY_STEP_MS
            progress = Prefs.chakraDelay(this@SettingsActivity) / DELAY_STEP_MS
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar, value: Int, user: Boolean) {
                    show(value * DELAY_STEP_MS)
                    if (user) {
                        Prefs.setChakraDelay(this@SettingsActivity, value * DELAY_STEP_MS)
                    }
                }

                override fun onStartTrackingTouch(bar: SeekBar) = Unit

                override fun onStopTrackingTouch(bar: SeekBar) = Unit
            })
        }
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(GAP_DP), 0, 0)
            addView(shown)
            addView(bar)
        }
    }

    private fun quickChoice(): View {
        val shown = TextView(this)
        fun show(ms: Int) {
            shown.text = getString(R.string.backspace_quick, ms)
        }
        show(Prefs.backspaceQuick(this))
        val bar = SeekBar(this).apply {
            max = (MAX_QUICK_MS - MIN_QUICK_MS) / QUICK_STEP_MS
            progress = (Prefs.backspaceQuick(this@SettingsActivity) - MIN_QUICK_MS) / QUICK_STEP_MS
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar, value: Int, user: Boolean) {
                    show(MIN_QUICK_MS + value * QUICK_STEP_MS)
                }

                override fun onStartTrackingTouch(bar: SeekBar) = Unit

                override fun onStopTrackingTouch(bar: SeekBar) {
                    Prefs.setBackspaceQuick(this@SettingsActivity, MIN_QUICK_MS + bar.progress * QUICK_STEP_MS)
                }
            })
        }
        return LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(GAP_DP), 0, 0)
            addView(shown)
            addView(hint(R.string.backspace_quick_hint))
            addView(bar)
        }
    }

    private fun orderList(all: List<LayoutInfo>): View {
        val order = Prefs.ordered(this, all).toMutableList()
        val enabled = Prefs.enabled(this, all).toMutableSet()
        val list = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        for (layout in order) {
            list.addView(orderRow(layout, list, order, enabled))
        }
        return list
    }

    @SuppressLint("ClickableViewAccessibility")
    private fun orderRow(
        layout: LayoutInfo,
        list: LinearLayout,
        order: MutableList<LayoutInfo>,
        enabled: MutableSet<String>,
    ): View {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = dp(ROW_DP)
        }
        val handle = TextView(this).apply {
            text = HANDLE
            textSize = HANDLE_SP
            contentDescription = getString(R.string.reorder_layout)
            setPadding(dp(GAP_DP), 0, dp(PADDING_DP), 0)
        }
        val box = CheckBox(this).apply {
            text = layout.name
            isChecked = layout.id in enabled
            setOnCheckedChangeListener { button, checked ->
                if (!checked && enabled.size <= 1) {
                    button.isChecked = true
                    return@setOnCheckedChangeListener
                }
                if (checked) enabled.add(layout.id) else enabled.remove(layout.id)
                Prefs.setEnabled(this@SettingsActivity, enabled)
            }
        }
        row.addView(handle)
        row.addView(box)
        var startY = 0f
        handle.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    startY = event.rawY
                    row.alpha = DRAG_ALPHA
                    scroll.requestDisallowInterceptTouchEvent(true)
                }
                MotionEvent.ACTION_MOVE -> {
                    row.translationY = event.rawY - startY
                    val from = order.indexOf(layout)
                    val step = row.height.coerceAtLeast(1)
                    val shift = (row.translationY / step).toInt()
                    val to = (from + shift).coerceIn(0, order.size - 1)
                    if (to != from) {
                        order.removeAt(from)
                        order.add(to, layout)
                        list.removeView(row)
                        list.addView(row, to)
                        startY += (to - from) * step
                        row.translationY = event.rawY - startY
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    row.translationY = 0f
                    row.alpha = 1f
                    Prefs.setOrder(this, order.map { it.id })
                }
            }
            true
        }
        return row
    }

    private fun packRows(packs: List<InstalledPack>): List<View> {
        val rows = ArrayList<View>()
        if (packs.isEmpty()) {
            rows.add(hint(R.string.no_packs))
        }
        for (pack in packs) {
            val size = String.format(java.util.Locale.ROOT, "%.1f", pack.size / BYTES_PER_MB)
            rows.add(LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                addView(TextView(context).apply {
                    text = getString(R.string.pack_row, pack.name, pack.version, size)
                    textSize = BODY_SP
                }, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
                addView(
                    outlined(R.string.pack_remove) { confirmRemove(pack) },
                    LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT),
                )
            })
        }
        rows.add(outlined(R.string.add_layout) { openPackPage() })
        rows.add(outlined(R.string.install_from_file) { pickPackFile() })
        return rows
    }

    private fun confirmRemove(pack: InstalledPack) {
        AlertDialog.Builder(this)
            .setMessage(getString(R.string.pack_remove_question, pack.name))
            .setPositiveButton(R.string.pack_remove) { _, _ ->
                runCatching { Packs.remove(this, pack) }
                build()
            }
            .setNegativeButton(android.R.string.cancel, null)
            .show()
    }

    private fun openPackPage() {
        runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(Packs.pageUrl(this)))) }
    }

    private fun pickPackFile() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
            putExtra(Intent.EXTRA_MIME_TYPES, arrayOf(Packs.MIME, "application/octet-stream", "application/zip"))
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
                putExtra(DocumentsContract.EXTRA_INITIAL_URI, DOWNLOADS)
            }
        }
        runCatching { startActivityForResult(intent, PICK_PACK) }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        val uri = data?.data
        if (requestCode != PICK_PACK || resultCode != RESULT_OK || uri == null) {
            return
        }
        if (!uri.toString().endsWith(".chakra") && !(DocumentsContract.isDocumentUri(this, uri) && named(uri))) {
            AlertDialog.Builder(this).setMessage(R.string.pack_not_a_pack).setPositiveButton(android.R.string.ok, null).show()
            return
        }
        startActivity(Intent(this, InstallActivity::class.java).apply {
            setData(uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        })
    }

    private fun named(uri: Uri): Boolean {
        val cursor = runCatching {
            contentResolver.query(uri, arrayOf(DocumentsContract.Document.COLUMN_DISPLAY_NAME), null, null, null)
        }.getOrNull() ?: return false
        return cursor.use { it.moveToFirst() && it.getString(0).orEmpty().endsWith(".chakra") }
    }

    private fun dp(value: Float): Int = (density * value).toInt()

    companion object {
        private const val PADDING_DP = 16f
        private const val PICK_PACK = 7
        private const val BODY_SP = 16f
        private const val BYTES_PER_MB = 1048576.0
        private val DOWNLOADS: Uri = Uri.parse("content://com.android.providers.downloads.documents/root/downloads")
        private const val GAP_DP = 8f
        private const val ROW_DP = 48f
        private const val CARD_CORNER_DP = 16f
        private const val PILL_DP = 24f
        private const val TITLE_SP = 14f
        private const val HINT_SP = 12f
        private const val HANDLE_SP = 22f
        private const val HANDLE = "≡"
        private const val DRAG_ALPHA = 0.6f
        private const val ACCENT_LIMIT = 0.85f
        private const val MAX_DELAY_MS = 300
        private const val DELAY_STEP_MS = 10
        private const val MIN_QUICK_MS = 100
        private const val MAX_QUICK_MS = 1000
        private const val QUICK_STEP_MS = 50
        private val SURFACE = Color.rgb(0xF4, 0xF5, 0xF2)
        private val CARD = Color.WHITE
    }
}
