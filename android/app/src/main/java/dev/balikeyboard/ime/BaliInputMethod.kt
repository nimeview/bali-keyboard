package dev.balikeyboard.ime

import android.content.SharedPreferences
import android.content.pm.ApplicationInfo
import android.inputmethodservice.InputMethodService
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import dev.balikeyboard.EngineLoader
import dev.balikeyboard.Settings
import dev.balikeyboard.core.EditAction
import dev.balikeyboard.core.Engine
import dev.balikeyboard.core.InputMode
import dev.balikeyboard.view.InputView
import dev.balikeyboard.view.Layout
import dev.balikeyboard.view.Script
import dev.balikeyboard.view.Sounds

/** Буквы латинские, слова превращаются в аксару. */
class BaliLatinKeyboard : BaliInputMethod("latin", InputMode.LATIN)

/** Балийские буквы на местах QWERTY. */
class BaliQwertyKeyboard : BaliInputMethod("qwerty", InputMode.AKSARA)

/**
 * Общая часть двух клавиатур. Для системы это разные клавиатуры, но они живут в одном процессе
 * и делят словарь и запомненные слова.
 */
abstract class BaliInputMethod(private val layoutId: String, private val mode: InputMode) :
    InputMethodService(), InputView.KeyboardListener, SharedPreferences.OnSharedPreferenceChangeListener {
    private companion object {
        /** Клавиатура, которая сейчас печатает: ядро одно на двоих. */
        var active: BaliInputMethod? = null
    }

    private lateinit var settings: Settings
    private lateinit var layout: Layout
    private lateinit var sounds: Sounds
    private var engine: Engine? = null
    private var view: InputView? = null
    private var policy = FieldPolicy.RAW

    override fun onCreate() {
        super.onCreate()
        settings = Settings(this)
        settings.prefs.registerOnSharedPreferenceChangeListener(this)
        layout = Layout.parse(read("layouts/$layoutId.json"))
        sounds = Sounds.parse(read("layouts/sounds.json"))
        EngineLoader.load(this) {
            engine = it
            it.importLearned(settings.learned)
            configure()
            refresh()
        }
    }

    private fun read(asset: String) = assets.open(asset).bufferedReader().use { it.readText() }

    override fun onDestroy() {
        settings.prefs.unregisterOnSharedPreferenceChangeListener(this)
        super.onDestroy()
    }

    override fun onSharedPreferenceChanged(prefs: SharedPreferences, key: String?) {
        if (key == Settings.EMOJI) return
        if (key == Settings.LEARNED) {
            // Свою запись не перечитываем, а сброс из приложения забираем.
            val e = engine?.takeIf { it.exportLearned() != settings.learned } ?: return
            e.forgetLearned()
            e.importLearned(settings.learned)
            return refresh()
        }
        configure()
        view?.keys?.hints = settings.hints
        refresh()
    }

    private fun configure() {
        if (active !== this) return
        engine?.setOptions(settings.engine(mayLearn()))
        engine?.setMode(mode, "")
    }

    private fun mayLearn(): Boolean {
        val info = currentInputEditorInfo
        return settings.learn && policy == FieldPolicy.TEXT && (info == null || !FieldPolicy.forbidsLearning(info.imeOptions))
    }

    /** Ядро, если в этом поле оно нужно. Балийские знаки всегда идут через него: оно следит за их порядком. */
    private fun engineHere(): Engine? = engine.takeIf { policy.converts || mode == InputMode.AKSARA }

    /** Выполняет шаг, при котором латиница остаётся латиницей. */
    private inline fun <T> Engine.keepingLatin(keep: Boolean, step: () -> T): T {
        if (!keep) return step()
        val usual = settings.engine(mayLearn())
        setOptions(usual.copy(keepLatin = true))
        return step().also { setOptions(usual) }
    }

    // Экран

    override fun onEvaluateFullscreenMode() = false

    /** В отладочной сборке показываем клавиши и при подключённой физической клавиатуре: так устроен Waydroid. */
    override fun onEvaluateInputViewShown(): Boolean =
        super.onEvaluateInputViewShown() || applicationInfo.flags and ApplicationInfo.FLAG_DEBUGGABLE != 0

    override fun onCreateInputView(): View = InputView(this, sounds, this).also {
        view = it
        it.keys.hints = settings.hints
    }

    override fun onStartInput(info: EditorInfo, restarting: Boolean) {
        super.onStartInput(info, restarting)
        active = this
        // Черновик прежнего поля не должен попасть в новое.
        engine?.reset()
        policy = FieldPolicy.of(info.inputType)
        configure()
    }

    override fun onStartInputView(info: EditorInfo, restarting: Boolean) {
        super.onStartInputView(info, restarting)
        // Числовые поля принимают только обычные цифры, поэтому начинаем с них; балийские рядом.
        val digits = if ("arabic" in layout.layers) "arabic" else "num"
        view?.keys?.setLayout(layout, if (FieldPolicy.startsWithDigits(info.inputType)) digits else "base")
        view?.showEmoji(null)
        refresh()
        // Сразу после смены клавиатуры поле может ещё не отдавать свой текст: спрашиваем ещё раз.
        view?.removeCallbacks(lateRefresh)
        view?.postDelayed(lateRefresh, 250)
    }

    override fun onFinishInputView(finishing: Boolean) {
        saveWords()
        super.onFinishInputView(finishing)
    }

    private fun saveWords() {
        engine?.exportLearned()?.let { if (it != settings.learned) settings.learned = it }
    }

    override fun onFinishInput() {
        if (active === this) engine?.reset()
        super.onFinishInput()
    }

    // Нажатия

    /** Выполняет шаг ядра над полем ввода. */
    private inline fun edit(ic: InputConnection, step: (before: String) -> List<EditAction>) {
        val e = engine ?: return
        val before = Editing.before(ic, e.draft())
        Editing.apply(ic, step(before), before)
    }

    override fun onText(text: String) {
        val ic = currentInputConnection ?: return
        // Пока словарь загружается, вводим как есть.
        val e = engineHere()
        if (e == null) ic.commitText(text, 1)
        else edit(ic) { before -> e.keepingLatin(policy.keepsLatin(text, before)) { e.input(text, before) } }
        refresh()
    }

    override fun onAction(action: Layout.Action) {
        val ic = currentInputConnection ?: return
        val e = engineHere()
        when (action) {
            Layout.Action.SPACE -> if (e == null) ic.commitText(" ", 1) else edit(ic) { e.space(it) }
            Layout.Action.BACKSPACE -> backspace(ic, e)
            Layout.Action.ENTER -> enter(ic, e)
            // По всем включённым клавиатурам, не только нашим.
            Layout.Action.NEXT -> {
                if (e != null) edit(ic) { finishWord(e, it) }
                if (!switchToNextInputMethod(false)) onNextLongPress()
            }
            Layout.Action.EMOJI -> {
                if (e != null) edit(ic) { finishWord(e, it) }
                view?.showEmoji(if (mode == InputMode.LATIN) "ABC" else "\u1B33\u1B26")
            }
            else -> Unit
        }
        refresh()
    }

    private fun finishWord(e: Engine, before: String) =
        e.keepingLatin(policy.keepsLatin(null, before)) { e.moved(before) }

    private fun backspace(ic: InputConnection, e: Engine?) {
        val selected = !ic.getSelectedText(0).isNullOrEmpty()
        val before = if (e == null || selected) "" else Editing.before(ic, e.draft())
        when {
            selected -> ic.commitText("", 1)
            e == null || before.isEmpty() && e.draft().isEmpty() -> Editing.key(ic, KeyEvent.KEYCODE_DEL)
            else -> Editing.apply(ic, e.backspace(before), before)
        }
    }

    private fun enter(ic: InputConnection, e: Engine?) {
        val action = FieldPolicy.enterAction(currentInputEditorInfo?.imeOptions ?: 0)
        if (action != null) {
            // «Отправить» или «Найти»: сначала завершаем слово.
            if (e != null) edit(ic) { finishWord(e, it) }
            ic.performEditorAction(action)
        } else if (e == null) Editing.key(ic, KeyEvent.KEYCODE_ENTER)
        else edit(ic) { e.enter(it) }
    }

    override fun onPick(index: Int) {
        val ic = currentInputConnection ?: return
        val e = engine ?: return
        edit(ic) { e.pick(index.toUInt(), it) }
        saveWords()
        refresh()
    }

    override fun onForget(word: String) {
        engine?.forgetWord(word)
        saveWords()
        refresh()
    }

    override var recentEmoji: List<String>
        get() = settings.recentEmoji
        set(value) {
            if (mayLearn()) settings.recentEmoji = value
        }

    override fun onNextLongPress() = getSystemService(InputMethodManager::class.java).showInputMethodPicker()

    override fun onUpdateSelection(oldStart: Int, oldEnd: Int, start: Int, end: Int, draftStart: Int, draftEnd: Int) {
        super.onUpdateSelection(oldStart, oldEnd, start, end, draftStart, draftEnd)
        if (active !== this) return
        val e = engine ?: return
        val ic = currentInputConnection ?: return
        val left = draftEnd >= 0 && (start != draftEnd || end != draftEnd)
        if (left && e.draft().isNotEmpty()) {
            // Пользователь переставил курсор: слово завершается на своём месте, курсор остаётся у пользователя.
            val text = finishWord(e, "").filterIsInstance<EditAction.Commit>().joinToString("") { it.text }
            ic.beginBatchEdit()
            ic.commitText(text, 1)
            ic.setSelection(
                Editing.shifted(start, draftStart, draftEnd, text.length),
                Editing.shifted(end, draftStart, draftEnd, text.length),
            )
            ic.endBatchEdit()
        }
        refresh()
    }

    private val lateRefresh = Runnable { if (active === this) refresh() }

    private fun refresh() {
        val view = view ?: return
        val e = engine
        val ic = currentInputConnection
        if (e == null || ic == null || !policy.suggests) {
            view.keys.subjoined = false
            return view.clearSuggestions()
        }
        val before = Editing.before(ic, e.draft())
        view.keys.subjoined = mode == InputMode.AKSARA && before.endsWith(Script.ADEG)
        view.suggest(e.suggestions(before), settings.readings)
    }
}
