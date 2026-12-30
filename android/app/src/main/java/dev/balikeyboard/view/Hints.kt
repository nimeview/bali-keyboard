package dev.balikeyboard.view

import org.json.JSONObject

/** Латинская подпись в углу балийской клавиши. */
enum class Hints {
    /** Как читается знак: `ta`, `tha`, `ṭa`. */
    SOUND,

    /** Какая это клавиша на компьютере: `t`. */
    KEY,

    /** Без латиницы. */
    NONE;

    companion object {
        fun of(name: String?): Hints = entries.firstOrNull { it.name == name } ?: NONE
    }
}

/** Чтения знаков из общей папки `layouts`. */
class Sounds(private val table: Map<String, String>) {
    operator fun get(text: String): String = table[text] ?: ""

    companion object {
        fun parse(json: String): Sounds {
            val root = JSONObject(json)
            return Sounds(root.keys().asSequence().associateWith { root.getString(it) })
        }
    }
}
