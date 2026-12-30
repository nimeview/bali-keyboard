package dev.balikeyboard.debug

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import java.io.File

/** Отладочная сборка: последнее падение пишется в файл, его показывает `balikeyboard://crash`. Поставщик данных запускается раньше остального кода. */
class CrashLog : ContentProvider() {
    override fun onCreate(): Boolean {
        val file = file(context!!)
        val system = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, error ->
            file.writeText(error.stackTraceToString())
            system?.uncaughtException(thread, error)
        }
        return true
    }

    override fun query(uri: Uri, p: Array<String>?, s: String?, a: Array<String>?, o: String?) = null
    override fun getType(uri: Uri) = null
    override fun insert(uri: Uri, values: ContentValues?) = null
    override fun delete(uri: Uri, s: String?, a: Array<String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, s: String?, a: Array<String>?) = 0

    companion object {
        /** Доступно и до разблокировки телефона. */
        fun file(context: Context) = File(context.createDeviceProtectedStorageContext().filesDir, "crash.txt")
    }
}
