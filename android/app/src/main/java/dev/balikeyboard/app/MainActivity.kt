package dev.balikeyboard.app

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.os.Bundle
import android.provider.Settings.ACTION_INPUT_METHOD_SETTINGS
import android.provider.Settings.Secure
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.InputMethodManager
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView
import dev.balikeyboard.R
import dev.balikeyboard.Settings
import dev.balikeyboard.ime.BaliLatinKeyboard
import dev.balikeyboard.ime.BaliQwertyKeyboard
import dev.balikeyboard.view.Hints

/** Включение клавиатуры, поле для пробы и настройки. */
class MainActivity : Activity() {
    private lateinit var settings: Settings
    private lateinit var status: TextView
    private lateinit var field: EditText
    private var offered = false
    private val dp get() = resources.displayMetrics.density

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        settings = Settings(this)
        val column = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val side = (20 * dp).toInt()
            setPadding(side, side, side, side * 2)
        }
        column.add(text(getString(R.string.app_name), 26f))
        status = text("", 16f)
        column.add(status)
        column.add(button(R.string.step_enable) { startActivity(Intent(ACTION_INPUT_METHOD_SETTINGS)) })
        column.add(button(R.string.step_choose) { inputMethods.showInputMethodPicker() })
        field = EditText(this).apply {
            setHint(R.string.try_hint)
            minLines = 3
            textSize = 20f
            gravity = Gravity.TOP
        }
        column.add(field)
        column.add(text(getString(R.string.settings), 20f))
        column.add(switch(R.string.opt_readings, Settings.READINGS, false))
        column.add(text(getString(R.string.hints), 16f))
        column.add(hints())
        column.add(switch(R.string.opt_keep_latin, Settings.KEEP_LATIN, false))
        column.add(switch(R.string.opt_autocorrect, Settings.AUTOCORRECT, true))
        column.add(switch(R.string.opt_learn, Settings.LEARN, true))
        column.add(button(R.string.forget, ::askToForget))
        column.add(text(getString(R.string.about), 14f))
        setContentView(ScrollView(this).apply {
            fitsSystemWindows = true
            // На планшете строки во всю ширину неудобно читать.
            val width = minOf(resources.displayMetrics.widthPixels, (600 * dp).toInt())
            addView(column, FrameLayout.LayoutParams(width, WRAP_CONTENT, Gravity.CENTER_HORIZONTAL))
        })
    }

    private val inputMethods get() = getSystemService(InputMethodManager::class.java)

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (!hasFocus) return
        val enabled = inputMethods.enabledInputMethodList.map { it.serviceName }
        status.text = listOf(
            R.string.keyboard_latin to BaliLatinKeyboard::class.java,
            R.string.keyboard_qwerty to BaliQwertyKeyboard::class.java,
        ).joinToString("\n") { (name, service) ->
            "${getString(name)}: ${getString(if (service.name in enabled) R.string.on else R.string.off)}"
        }
        val chosen = Secure.getString(contentResolver, Secure.DEFAULT_INPUT_METHOD)?.startsWith("$packageName/") == true
        // Всё настроено: сразу предлагаем попробовать.
        if (chosen && !offered) {
            offered = true
            field.requestFocus()
            inputMethods.showSoftInput(field, 0)
        }
    }

    /** Слова копятся сами, здесь их можно только сбросить. */
    private fun askToForget() {
        AlertDialog.Builder(this).setMessage(R.string.forget_question)
            .setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton(R.string.forget) { _, _ -> settings.learned = "" }
            .show()
    }

    private fun button(label: Int, action: () -> Unit) = Button(this).apply {
        setText(label)
        setOnClickListener { action() }
    }

    private fun LinearLayout.add(view: View) =
        addView(view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = (12 * dp).toInt() })

    private fun text(value: String, size: Float) = TextView(this).apply {
        text = value
        textSize = size
    }

    private fun hints() = RadioGroup(this).apply {
        val labels = mapOf(Hints.SOUND to R.string.hints_sound, Hints.KEY to R.string.hints_key, Hints.NONE to R.string.hints_none)
        for ((value, label) in labels) addView(RadioButton(context).apply {
            id = value.ordinal + 1
            setText(label)
            textSize = 16f
            minHeight = (44 * dp).toInt()
        })
        check(settings.hints.ordinal + 1)
        setOnCheckedChangeListener { _, id ->
            settings.prefs.edit().putString(Settings.HINTS, Hints.entries[id - 1].name).apply()
        }
    }

    private fun switch(label: Int, key: String, default: Boolean) = Switch(this).apply {
        setText(label)
        textSize = 16f
        minHeight = (48 * dp).toInt()
        isChecked = settings.prefs.getBoolean(key, default)
        setOnCheckedChangeListener { _, on -> settings.prefs.edit().putBoolean(key, on).apply() }
    }
}
