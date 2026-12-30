package dev.balikeyboard

import android.content.Context
import android.content.SharedPreferences
import dev.balikeyboard.core.EngineOptions
import dev.balikeyboard.view.Hints

/** Настройки и слова пользователя. Хранятся только на устройстве, в резервную копию не попадают. */
class Settings(context: Context) {
    val prefs: SharedPreferences = context.getSharedPreferences("keyboard", Context.MODE_PRIVATE)

    val readings get() = prefs.getBoolean(READINGS, false)
    val hints get() = Hints.of(prefs.getString(HINTS, null))
    val learn get() = prefs.getBoolean(LEARN, true)
    var learned: String
        get() = prefs.getString(LEARNED, "") ?: ""
        set(value) = prefs.edit().putString(LEARNED, value).apply()

    /** Смайликов с пробелом внутри не бывает. */
    var recentEmoji: List<String>
        get() = prefs.getString(EMOJI, "").orEmpty().split(' ').filter(String::isNotEmpty)
        set(value) = prefs.edit().putString(EMOJI, value.joinToString(" ")).apply()

    fun engine(mayLearn: Boolean) = EngineOptions(
        keepLatin = prefs.getBoolean(KEEP_LATIN, false),
        acceptGenerated = true,
        autocorrect = prefs.getBoolean(AUTOCORRECT, true),
        learn = learn && mayLearn,
    )

    companion object {
        const val READINGS = "readings"
        const val HINTS = "hints"
        const val KEEP_LATIN = "keep_latin"
        const val AUTOCORRECT = "autocorrect"
        const val LEARN = "learn"
        const val LEARNED = "learned"
        const val EMOJI = "emoji"
    }
}
