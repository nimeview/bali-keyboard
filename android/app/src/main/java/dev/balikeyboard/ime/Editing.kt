package dev.balikeyboard.ime

import android.view.KeyEvent
import android.view.inputmethod.InputConnection
import dev.balikeyboard.core.EditAction

/** Переносит действия ядра в поле ввода. */
object Editing {
    private const val CONTEXT = 96

    /** Текст перед курсором без черновика: Android включает черновик в ответ. */
    fun before(ic: InputConnection, draft: String): String =
        (ic.getTextBeforeCursor(CONTEXT + draft.length, 0) ?: "").toString().removeSuffix(draft)

    fun apply(ic: InputConnection, actions: List<EditAction>, before: String) {
        // Обычный символ удаляет само приложение: оно знает про эмодзи и составные знаки.
        val only = actions.singleOrNull()
        if (only is EditAction.Delete && only.count == 1u && !before.last().isBalinese()) {
            key(ic, KeyEvent.KEYCODE_DEL)
            return
        }
        ic.beginBatchEdit()
        var replacing = false
        for (action in actions) {
            when (action) {
                is EditAction.Compose ->
                    // Пустой черновик перед вставкой не стираем отдельно: commitText заменит его сам.
                    if (action.text.isEmpty() && actions.last() is EditAction.Commit) replacing = true
                    else ic.setComposingText(action.text, 1)
                is EditAction.Commit -> ic.commitText(action.text, 1)
                is EditAction.Delete -> {
                    if (replacing) ic.setComposingText("", 1)
                    ic.deleteSurroundingTextInCodePoints(action.count.toInt(), 0)
                }
            }
        }
        ic.endBatchEdit()
    }

    /** Куда встаёт курсор, если черновик [start, end) заменён текстом другой длины. */
    fun shifted(cursor: Int, start: Int, end: Int, length: Int): Int = when {
        cursor <= start -> cursor
        cursor >= end -> cursor + length - (end - start)
        else -> start + length
    }

    fun key(ic: InputConnection, code: Int) {
        ic.sendKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, code))
        ic.sendKeyEvent(KeyEvent(KeyEvent.ACTION_UP, code))
    }

    fun Char.isBalinese() = this in '\u1B00'..'\u1B7F'
}
