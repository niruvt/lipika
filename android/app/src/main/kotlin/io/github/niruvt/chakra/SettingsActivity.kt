package io.github.niruvt.chakra

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.provider.Settings
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.ScrollView
import android.widget.TextView

class SettingsActivity : Activity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pad = (resources.displayMetrics.density * PADDING_DP).toInt()
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
        }
        column.addView(Button(this).apply {
            text = getString(R.string.enable_keyboard)
            setOnClickListener { startActivity(Intent(Settings.ACTION_INPUT_METHOD_SETTINGS)) }
        })
        column.addView(Button(this).apply {
            text = getString(R.string.choose_keyboard)
            setOnClickListener {
                val manager = getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager
                manager.showInputMethodPicker()
            }
        })
        column.addView(heading(R.string.layouts))
        val all = runCatching { Prefs.layouts(this) }.getOrDefault(emptyList())
        val enabled = Prefs.enabled(this, all).toMutableSet()
        for (layout in all) {
            column.addView(CheckBox(this).apply {
                text = layout.name
                isChecked = layout.id in enabled
                setOnCheckedChangeListener { _, checked ->
                    if (checked) enabled.add(layout.id) else enabled.remove(layout.id)
                    Prefs.setEnabled(this@SettingsActivity, enabled)
                }
            })
        }
        column.addView(heading(R.string.typing))
        column.addView(flag(R.string.suggestions, Prefs.SUGGESTIONS_FLAG, Prefs.suggestions(this)))
        column.addView(flag(R.string.auto_space, Prefs.AUTO_SPACE_FLAG, Prefs.autoSpace(this)))
        column.addView(flag(R.string.swipe, Prefs.SWIPE_FLAG, Prefs.swipe(this)))
        column.addView(flag(R.string.learning, Prefs.LEARNING_FLAG, Prefs.learning(this)))
        column.addView(Button(this).apply {
            text = getString(R.string.forget_learning)
            setOnClickListener {
                UserKey.forget(this@SettingsActivity)
                Prefs.touch(this@SettingsActivity)
                text = getString(R.string.learning_forgotten)
            }
        })
        column.addView(heading(R.string.keyboard_height))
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
        column.addView(group)
        val version = Native.unicodeVersion().joinToString(".")
        column.addView(TextView(this).apply { text = getString(R.string.unicode_version, version) })
        setContentView(ScrollView(this).apply { addView(column) })
    }

    private fun flag(text: Int, name: String, value: Boolean): CheckBox = CheckBox(this).apply {
        setText(text)
        isChecked = value
        setOnCheckedChangeListener { _, checked -> Prefs.setFlag(this@SettingsActivity, name, checked) }
    }

    private fun heading(text: Int): TextView = TextView(this).apply {
        setText(text)
        textSize = HEADING_SP
        setPadding(0, (resources.displayMetrics.density * PADDING_DP).toInt(), 0, 0)
    }

    companion object {
        private const val PADDING_DP = 16f
        private const val HEADING_SP = 18f
    }
}
