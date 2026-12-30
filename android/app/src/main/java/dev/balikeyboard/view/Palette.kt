package dev.balikeyboard.view

import android.content.Context
import android.graphics.Typeface
import dev.balikeyboard.R

/** Цвета темы и шрифт аксары. */
class Palette(context: Context) {
    val board = context.getColor(R.color.board)
    val key = context.getColor(R.color.key)
    val special = context.getColor(R.color.special)
    val pressed = context.getColor(R.color.pressed)
    val accent = context.getColor(R.color.accent)
    val onAccent = context.getColor(R.color.on_accent)
    val text = context.getColor(R.color.text)
    val muted = context.getColor(R.color.muted)
    val divider = context.getColor(R.color.divider)
    val bubble = context.getColor(R.color.bubble)
    val aksara: Typeface = font(context)

    companion object {
        private var cached: Typeface? = null

        private fun font(context: Context): Typeface =
            cached ?: Typeface.createFromAsset(context.assets, "NotoSansBalinese-Regular.ttf").also { cached = it }
    }
}

object Script {
    const val ADEG = '\u1B44'

    fun isBalinese(text: String) = text.any { it in '\u1B00'..'\u1B7F' }

    private fun isMark(c: Char) = c in '\u1B00'..'\u1B04' || c in '\u1B34'..'\u1B44'
    /** Подписная форма есть у согласных, ra repa и la lenga; у остальных гласных её нет и в шрифте. */
    private fun canSubjoin(c: Char) = c in '\u1B13'..'\u1B33' || c in '\u1B45'..'\u1B4C' || c in '\u1B0B'..'\u1B0E'

    /** Что нарисовать на клавише. После adeg-adeg буквы показывают подписную форму. */
    fun face(text: String, subjoined: Boolean = false): String = when {
        text == "\u200C" -> "ZWNJ"
        text.isEmpty() -> text
        isMark(text[0]) -> "\u25CC$text"
        subjoined && canSubjoin(text[0]) -> "\u25CC$ADEG$text"
        else -> text
    }

    /** Цифры и пунктуация: у некоторых длинный хвост, поэтому весь ряд рисуем мельче. */
    fun isNumber(face: String) = face.any { it in '\u1B4E'..'\u1B7F' }

    /** Знак по обе стороны от кружка: ему нужен кегль поменьше. */
    fun isWide(face: String) = face.any { it in "\u1B3D\u1B40\u1B41\u1B43" }
}
