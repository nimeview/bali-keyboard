package dev.balikeyboard

import android.view.inputmethod.InputConnection
import dev.balikeyboard.core.EditAction
import dev.balikeyboard.ime.Editing
import java.lang.reflect.Proxy
import org.junit.Assert.assertEquals
import org.junit.Test

/** Поле ввода с курсором в конце: текст и черновик, как их видит приложение. */
private class Field(var text: String = "", var draft: String = "") {
    var deleteKeys = 0
    val ic = Proxy.newProxyInstance(javaClass.classLoader, arrayOf(InputConnection::class.java)) { _, method, args ->
        when (method.name) {
            "setComposingText" -> draft = args[0].toString()
            "commitText" -> { text += args[0]; draft = "" }
            "deleteSurroundingTextInCodePoints" -> text = text.dropLast(args[0] as Int)
            "getTextBeforeCursor" -> return@newProxyInstance text + draft
            "sendKeyEvent" -> deleteKeys++
        }
        true
    } as InputConnection
}

class EditingTest {
    @Test
    fun contextDoesNotIncludeDraft() {
        assertEquals("ᬩᬮᬶ ", Editing.before(Field("ᬩᬮᬶ ", "sane").ic, "sane"))
    }

    @Test
    fun commitReplacesDraft() {
        val f = Field("", "bali")
        Editing.apply(f.ic, listOf(EditAction.Compose(""), EditAction.Commit("ᬩᬮᬶ ")), "")
        assertEquals("ᬩᬮᬶ " to "", f.text to f.draft)
    }

    @Test
    fun undoBringsLatinBack() {
        val f = Field("ᬩᬮᬶ ")
        Editing.apply(f.ic, listOf(EditAction.Delete(4u), EditAction.Compose("bali")), "ᬩᬮᬶ ")
        assertEquals("" to "bali", f.text to f.draft)
    }

    @Test
    fun aksaraIsDeletedByCodePointsButEmojiByTheApp() {
        val aksara = Field("ᬓ᭄ᬱ")
        Editing.apply(aksara.ic, listOf(EditAction.Delete(2u)), "ᬓ᭄ᬱ")
        assertEquals("ᬓ" to 0, aksara.text to aksara.deleteKeys)
        val emoji = Field("👍🏽")
        Editing.apply(emoji.ic, listOf(EditAction.Delete(1u)), "👍🏽")
        assertEquals("👍🏽" to 2, emoji.text to emoji.deleteKeys)
    }

    @Test
    fun cursorKeepsItsPlaceWhenWordChangesLength() {
        assertEquals(2, Editing.shifted(2, 5, 9, 3))
        assertEquals(11, Editing.shifted(12, 5, 9, 3))
        assertEquals(8, Editing.shifted(7, 5, 9, 3))
    }
}
