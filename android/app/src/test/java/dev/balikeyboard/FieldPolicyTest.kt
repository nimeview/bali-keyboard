package dev.balikeyboard

import android.text.InputType.*
import android.view.inputmethod.EditorInfo
import dev.balikeyboard.ime.FieldPolicy
import org.junit.Assert.*
import org.junit.Test

class FieldPolicyTest {
    @Test
    fun passwordsAreTypedAsIsAndNeverShown() {
        for (type in listOf(
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_PASSWORD,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_VISIBLE_PASSWORD,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_WEB_PASSWORD,
            TYPE_CLASS_NUMBER or TYPE_NUMBER_VARIATION_PASSWORD,
        )) {
            val policy = FieldPolicy.of(type)
            assertEquals(FieldPolicy.PASSWORD, policy)
            assertFalse(policy.converts || policy.suggests)
        }
    }

    @Test
    fun addressesAcceptBalinese() {
        for (type in listOf(
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_EMAIL_ADDRESS,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_WEB_EMAIL_ADDRESS,
            TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_URI,
        )) {
            val policy = FieldPolicy.of(type)
            assertEquals(FieldPolicy.ADDRESS, policy)
            assertTrue(policy.converts && policy.suggests)
        }
        for (type in listOf(TYPE_CLASS_NUMBER, TYPE_CLASS_PHONE, TYPE_CLASS_DATETIME, TYPE_NULL)) {
            assertEquals(FieldPolicy.RAW, FieldPolicy.of(type))
        }
    }

    @Test
    fun siteNamesSurviveButPhrasesConvert() {
        val address = FieldPolicy.ADDRESS
        // google . com, name@, одно слово и ввод
        assertTrue(address.keepsLatin(".", ""))
        assertTrue(address.keepsLatin("@", ""))
        assertTrue(address.keepsLatin(null, "https://"))
        assertFalse(address.keepsLatin("a", ""))
        // «basa bali» и ввод: предыдущее слово уже аксара
        assertFalse(address.keepsLatin(null, "\u1B29\u1B32 "))
        assertFalse(FieldPolicy.TEXT.keepsLatin(".", ""))
    }

    @Test
    fun messagesAreConverted() {
        assertEquals(FieldPolicy.TEXT, FieldPolicy.of(TYPE_CLASS_TEXT or TYPE_TEXT_VARIATION_SHORT_MESSAGE or TYPE_TEXT_FLAG_MULTI_LINE))
    }

    @Test
    fun enterSendsOrBreaksLine() {
        assertEquals(EditorInfo.IME_ACTION_SEND, FieldPolicy.enterAction(EditorInfo.IME_ACTION_SEND))
        assertNull(FieldPolicy.enterAction(EditorInfo.IME_ACTION_SEND or EditorInfo.IME_FLAG_NO_ENTER_ACTION))
        assertNull(FieldPolicy.enterAction(EditorInfo.IME_ACTION_UNSPECIFIED))
        assertTrue(FieldPolicy.forbidsLearning(EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING))
    }
}
