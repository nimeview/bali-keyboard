package dev.balikeyboard.ime

import android.text.InputType
import android.view.inputmethod.EditorInfo

/**
 * Особенности поля ввода. Ни одно поле не запрещает балийский: Bali QWERTY вводит его везде.
 * Различается только то, что Bali Latin превращает сама.
 */
enum class FieldPolicy(
    /** Bali Latin превращает слова в аксару. */
    val converts: Boolean,
    /** Показывать подсказки и запоминать выбор. */
    val suggests: Boolean,
) {
    TEXT(true, true),

    /** Адрес сайта или почта: слова превращаются, но `google.com` остаётся собой. */
    ADDRESS(true, true),

    /** Пароль: текста не видно, поэтому он вводится ровно так, как набран, и нигде не показывается. */
    PASSWORD(false, false),

    /** Числа и поля без текста, например терминал. */
    RAW(false, false);

    /**
     * Оставить набранную латиницу как есть. `input` это нажатый знак или null, если слово завершает
     * клавиша ввода или уход из поля.
     */
    fun keepsLatin(input: String?, before: String): Boolean = when {
        this != ADDRESS -> false
        input == null -> before.trimEnd().lastOrNull()?.let { it in '\u1B00'..'\u1B7F' } != true
        else -> input.none(Char::isLetter)
    }

    companion object {
        fun of(inputType: Int): FieldPolicy {
            val variation = inputType and InputType.TYPE_MASK_VARIATION
            return when (inputType and InputType.TYPE_MASK_CLASS) {
                InputType.TYPE_CLASS_TEXT -> when (variation) {
                    InputType.TYPE_TEXT_VARIATION_PASSWORD,
                    InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
                    InputType.TYPE_TEXT_VARIATION_WEB_PASSWORD -> PASSWORD
                    InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
                    InputType.TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
                    InputType.TYPE_TEXT_VARIATION_URI -> ADDRESS
                    else -> TEXT
                }
                InputType.TYPE_CLASS_NUMBER ->
                    if (variation == InputType.TYPE_NUMBER_VARIATION_PASSWORD) PASSWORD else RAW
                InputType.TYPE_CLASS_PHONE, InputType.TYPE_CLASS_DATETIME -> RAW
                // TYPE_NULL: терминалы и игры ждут обычных нажатий.
                else -> RAW
            }
        }

        fun startsWithDigits(inputType: Int): Boolean = when (inputType and InputType.TYPE_MASK_CLASS) {
            InputType.TYPE_CLASS_NUMBER, InputType.TYPE_CLASS_PHONE, InputType.TYPE_CLASS_DATETIME -> true
            else -> false
        }

        /** Поле просит не запоминать введённое (режим инкогнито). */
        fun forbidsLearning(imeOptions: Int): Boolean =
            imeOptions and EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING != 0

        /** Действие клавиши ввода или null, если она переводит строку. */
        fun enterAction(imeOptions: Int): Int? {
            val action = imeOptions and EditorInfo.IME_MASK_ACTION
            return action.takeIf {
                imeOptions and EditorInfo.IME_FLAG_NO_ENTER_ACTION == 0 &&
                    it != EditorInfo.IME_ACTION_NONE && it != EditorInfo.IME_ACTION_UNSPECIFIED
            }
        }
    }
}
