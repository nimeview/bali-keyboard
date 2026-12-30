package dev.balikeyboard

import dev.balikeyboard.view.Hints
import dev.balikeyboard.view.Layout
import dev.balikeyboard.view.Script
import dev.balikeyboard.view.Sounds
import java.io.File
import org.junit.Assert.*
import org.junit.Test

class LayoutTest {
    private fun load(id: String) = Layout.parse(File("../../layouts/$id.json").readText())

    @Test
    fun sharedLayoutsAreReadable() {
        for (id in listOf("latin", "qwerty")) {
            val layout = load(id)
            assertTrue(layout.layers.keys.containsAll(listOf("base", "shift", "num")))
            for (rows in layout.layers.values) {
                assertEquals(4, rows.size)
                rows.flatten().filter { it.action == Layout.Action.LAYER }.forEach { assertTrue(it.target in layout.layers) }
            }
        }
        assertEquals("q", load("latin").layers.getValue("base")[0][0].text)
        assertEquals("\u1B02", load("qwerty").layers.getValue("base")[0][0].text)
    }

    @Test
    fun similarLettersHaveDifferentSounds() {
        val sounds = Sounds.parse(File("../../layouts/sounds.json").readText())
        assertEquals(4, listOf("\u1B22", "\u1B23", "\u1B1D", "\u1B1E").map { sounds[it] }.filter { it.isNotEmpty() }.toSet().size)
        assertEquals("", sounds["q"])
        assertEquals(Hints.NONE, Hints.of(null))
        assertEquals(Hints.SOUND, Hints.of("SOUND"))
    }

    @Test
    fun marksAreShownOnDottedCircle() {
        assertEquals("\u25CC\u1B36", Script.face("\u1B36"))
        assertEquals("\u1B13", Script.face("\u1B13"))
        assertEquals("\u25CC\u1B44\u1B13", Script.face("\u1B13", subjoined = true))
        assertEquals("\u25CC\u1B44\u1B0B", Script.face("\u1B0B", subjoined = true))
        assertEquals("\u1B05", Script.face("\u1B05", subjoined = true))
    }
}
