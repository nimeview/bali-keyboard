package dev.balikeyboard

import android.content.Context
import android.os.Handler
import android.os.Looper
import dev.balikeyboard.core.Engine
import kotlin.concurrent.thread

/** Загружает словари в фоне один раз на процесс. */
object EngineLoader {
    private var engine: Engine? = null
    private var loading = false
    private val waiting = mutableListOf<(Engine) -> Unit>()

    /** Вызывать из главного потока; `ready` вызывается в нём же. */
    fun load(context: Context, ready: (Engine) -> Unit) {
        engine?.let { return ready(it) }
        waiting += ready
        if (loading) return
        loading = true
        val assets = context.applicationContext.assets
        thread(name = "dictionary") {
            fun read(name: String) = assets.open(name).bufferedReader().use { it.readText() }
            val loaded = Engine(listOf(read("words.tsv"), read("kamus.tsv")), read("bigrams.tsv"))
            Handler(Looper.getMainLooper()).post {
                engine = loaded
                loading = false
                waiting.forEach { it(loaded) }
                waiting.clear()
            }
        }
    }
}
