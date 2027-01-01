package app.yapadoo

import android.content.Context
import android.content.SharedPreferences
import androidx.core.content.edit

/** How the floating button looks and where it is. Kept apart from [Core], because only phones have one. */
class ButtonPlace(context: Context) {
    val notes: SharedPreferences = context.getSharedPreferences("button", Context.MODE_PRIVATE)

    /** In dp. One of [SIZES]. */
    var size: Int
        get() = notes.getInt("size", 48)
        set(value) = notes.edit { putInt("size", value) }

    /** Whether it gets smaller when it hasn't been used for a few seconds. */
    var shrinks: Boolean
        get() = notes.getBoolean("shrinks", false)
        set(value) = notes.edit { putBoolean("shrinks", value) }

    var onLeft: Boolean
        get() = notes.getBoolean("left", false)
        set(value) = notes.edit { putBoolean("left", value) }

    /** Between its lower edge and the keyboard, in pixels. */
    var above: Int
        get() = notes.getInt("above", -1)
        set(value) = notes.edit { putInt("above", value) }

    /** When it shows again after the user dragged it away, or 0. */
    var hiddenUntil: Long
        get() = notes.getLong("hidden_until", 0).takeIf { it > System.currentTimeMillis() } ?: 0
        set(value) = notes.edit { putLong("hidden_until", value) }

    companion object {
        val SIZES = listOf(40, 48, 56, 64)
        const val HIDE_MINUTES = 10
    }
}
