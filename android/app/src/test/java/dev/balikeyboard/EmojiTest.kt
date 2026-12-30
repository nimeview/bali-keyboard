package dev.balikeyboard

import dev.balikeyboard.view.Emoji
import java.io.File
import org.junit.Assert.*
import org.junit.Test

class EmojiTest {
    @Test
    fun emojiAreGroupedAndUnknownOnesAreHidden() {
        val tsv = File("../../data/emoji/emoji.tsv").readText()
        val all = Emoji.parse(tsv) { true }
        assertEquals(listOf("people", "nature", "food", "activity", "travel", "objects", "symbols", "flags"), all.map { it.id })
        assertEquals("\uD83D\uDE00", all[0].list[0].text)
        assertEquals(5, all[0].list.first { it.text == "\uD83D\uDC4D" }.tones.size)
        val old = Emoji.parse(tsv) { false }
        assertTrue(old.sumOf { it.list.size } in 1000 until all.sumOf { it.list.size })
        assertEquals(listOf("c", "a", "b"), Emoji.recent(listOf("a", "b", "c"), "c"))
    }
}
