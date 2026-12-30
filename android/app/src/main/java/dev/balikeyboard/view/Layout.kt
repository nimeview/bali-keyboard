package dev.balikeyboard.view

import org.json.JSONArray
import org.json.JSONObject

/** Раскладка из общей с iPhone папки `layouts`. */
class Layout(val id: String, val name: String, val layers: Map<String, List<List<Key>>>) {
    class Key(
        /** Вводимый текст или надпись служебной клавиши. */
        val text: String,
        val hint: String,
        val alternatives: List<String>,
        val action: Action?,
        val target: String,
        val weight: Float,
    )

    enum class Action { SHIFT, BACKSPACE, ENTER, SPACE, NEXT, LAYER, EMOJI }

    companion object {
        fun parse(json: String): Layout {
            val root = JSONObject(json)
            val layers = root.getJSONObject("layers")
            return Layout(
                root.getString("id"),
                root.getString("name"),
                layers.keys().asSequence().associateWith { name ->
                    layers.getJSONArray(name).map { row -> (row as JSONArray).map { key(it as JSONObject) } }
                },
            )
        }

        private fun key(o: JSONObject) = Key(
            text = o.optString("t"),
            hint = o.optString("h"),
            alternatives = o.optJSONArray("l")?.map { it as String } ?: emptyList(),
            action = o.optString("a").takeIf { it.isNotEmpty() }?.let { Action.valueOf(it.uppercase()) },
            target = o.optString("v"),
            weight = o.optDouble("w", 1.0).toFloat(),
        )

        private fun <T> JSONArray.map(f: (Any) -> T): List<T> = (0 until length()).map { f(get(it)) }
    }
}
