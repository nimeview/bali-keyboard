package dev.balikeyboard.debug

import android.app.Activity
import android.content.Intent
import android.content.res.Configuration
import android.net.Uri
import android.os.Bundle
import android.os.SystemClock
import android.view.ContextThemeWrapper
import android.view.MotionEvent
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import dev.balikeyboard.EngineLoader
import dev.balikeyboard.app.MainActivity
import dev.balikeyboard.core.InputMode
import dev.balikeyboard.view.Hints
import dev.balikeyboard.view.InputView
import dev.balikeyboard.view.Layout
import dev.balikeyboard.view.Script
import dev.balikeyboard.view.Sounds

/**
 * Клавиатура в светлой и тёмной теме для проверки вида:
 * `waydroid app intent android.intent.action.VIEW 'balikeyboard://qwerty/num?before=…&touch=0.5,0.4&hints=SOUND&emoji=1'`.
 */
class PreviewActivity : Activity() {
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        show(intent.data)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        show(intent.data)
    }

    private fun read(name: String) = assets.open(name).bufferedReader().use { it.readText() }

    private fun show(uri: Uri?) {
        val id = uri?.host ?: "qwerty"
        // Главная страница приложения: `balikeyboard://app`, запись последнего падения: `crash`, нарочное падение: `fail`.
        if (id == "app") return startActivity(Intent(this, MainActivity::class.java))
        if (id == "fail") error("Нарочное падение: проверка записи")
        if (id == "crash") {
            val file = CrashLog.file(this)
            return setContentView(TextView(this).apply {
                fitsSystemWindows = true
                textSize = 10f
                text = if (file.exists()) file.readText() else "Падений не было"
            })
        }
        val layer = uri?.path?.trim('/')?.ifEmpty { null } ?: "base"
        val before = uri?.getQueryParameter("before") ?: ""
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        setContentView(ScrollView(this).apply {
            fitsSystemWindows = true
            addView(column)
        })
        for (night in listOf(Configuration.UI_MODE_NIGHT_NO, Configuration.UI_MODE_NIGHT_YES)) {
            val config = Configuration(resources.configuration).apply {
                uiMode = uiMode and Configuration.UI_MODE_NIGHT_MASK.inv() or night
            }
            val themed = ContextThemeWrapper(createConfigurationContext(config), android.R.style.Theme_DeviceDefault_InputMethod)
            val view = InputView(themed, Sounds.parse(read("layouts/sounds.json")), Silent)
            view.keys.hints = Hints.of(uri?.getQueryParameter("hints"))
            view.keys.setLayout(Layout.parse(read("layouts/$id.json")), layer)
            view.keys.subjoined = before.endsWith(Script.ADEG)
            column.addView(view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { bottomMargin = 24 })
            EngineLoader.load(this) { engine ->
                engine.setMode(if (id == "latin") InputMode.LATIN else InputMode.AKSARA, "")
                uri?.getQueryParameter("draft")?.let { engine.input(it, before) }
                view.suggest(engine.suggestions(before), uri?.getQueryParameter("readings") != null)
                engine.reset()
            }
            if (uri?.getQueryParameter("emoji") != null) view.post { view.showEmoji(if (id == "latin") "ABC" else "\u1B33\u1B26") }
            uri?.getQueryParameter("touch")?.split(',')?.map(String::toFloat)?.let { (x, y) ->
                view.postDelayed({
                    val now = SystemClock.uptimeMillis()
                    view.keys.dispatchTouchEvent(
                        MotionEvent.obtain(now, now, MotionEvent.ACTION_DOWN, x * view.keys.width, y * view.keys.height, 0),
                    )
                }, 300)
            }
        }
    }

    private object Silent : InputView.KeyboardListener {
        override var recentEmoji = listOf("\uD83D\uDE00", "\uD83D\uDE4F", "\u2764\uFE0F")
        override fun onText(text: String) = Unit
        override fun onAction(action: Layout.Action) = Unit
        override fun onNextLongPress() = Unit
        override fun onPick(index: Int) = Unit
        override fun onForget(word: String) = Unit
    }
}
