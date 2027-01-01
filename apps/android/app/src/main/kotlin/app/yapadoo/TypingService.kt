package app.yapadoo

import android.accessibilityservice.AccessibilityService
import android.content.BroadcastReceiver
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.SharedPreferences
import android.content.pm.PackageManager
import android.graphics.Rect
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_END_INT
import android.view.accessibility.AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_START_INT
import android.view.accessibility.AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE
import android.view.accessibility.AccessibilityWindowInfo
import android.view.inputmethod.EditorInfo
import org.json.JSONObject

/** How long a message, or the offer to undo, stays. */
private const val NOTICE = 6_000L

/**
 * Shows the button above the keyboard, listens, and types. It is an accessibility service because only those can put
 * text into other apps. The screens of the app aren't needed for any of this, so they don't take memory.
 */
class TypingService : AccessibilityService(), BarActions {
    private val main = Handler(Looper.getMainLooper())
    private lateinit var bar: Bar
    private lateinit var place: ButtonPlace
    private var microphone: Microphone? = null
    /** Listening, or working out the last words. */
    private var busy = false
    /** What the last dictation put into the text box. */
    private var typed = ""
    private var vibrates = true

    override fun onServiceConnected() {
        running = true
        place = ButtonPlace(this)
        place.notes.registerOnSharedPreferenceChangeListener(changed)
        bar = Bar(this, place, this)
        registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF))
        refreshSoon()
        onRunning?.invoke()
    }

    override fun onDestroy() {
        if (running) {
            running = false
            unregisterReceiver(screenOff)
            place.notes.unregisterOnSharedPreferenceChangeListener(changed)
            main.removeCallbacksAndMessages(null)
            if (busy) cancel()
            bar.hide()
        }
        super.onDestroy()
    }

    override fun onInterrupt() = Unit

    override fun onAccessibilityEvent(event: AccessibilityEvent) = refreshSoon()

    /** Nobody expects to be heard once the screen is off. */
    private val screenOff = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            microphone?.stop()
        }
    }

    private val changed = SharedPreferences.OnSharedPreferenceChangeListener { _, name ->
        if (name == "size" || name == "shrinks") bar.restyle()
        if (name == "hidden_until") refreshSoon()
    }

    // Whether and where the button shows.

    private var refreshing = false
    private val refresh = Runnable {
        refreshing = false
        val hidden = place.hiddenUntil
        if (hidden > 0 && !busy) {
            bar.hide()
            main.removeCallbacks(showAgain)
            main.postDelayed(showAgain, hidden - System.currentTimeMillis() + 100)
            return@Runnable
        }
        val keyboard = windows.firstOrNull { it.type == AccessibilityWindowInfo.TYPE_INPUT_METHOD }
        if (keyboard != null && canType()) {
            bar.show(Rect().also(keyboard::getBoundsInScreen).top)
        } else if (!busy && !bar.hasNotice) {
            bar.hide()
        }
    }

    private val showAgain = Runnable { refreshSoon() }

    /** Events come in bursts. The first one counts, so that the button is there as soon as the keyboard is. */
    private fun refreshSoon() {
        if (refreshing) return
        refreshing = true
        main.postDelayed(refresh, 40)
    }

    private fun canType(): Boolean {
        if (Build.VERSION.SDK_INT >= 33) {
            val method = inputMethod ?: return false
            return method.currentInputStarted && method.currentInputEditorInfo?.let { !isPassword(it.inputType) } == true
        }
        return focused() != null
    }

    private fun focused(): AccessibilityNodeInfo? =
        findFocus(AccessibilityNodeInfo.FOCUS_INPUT)?.takeIf { it.isEditable && !it.isPassword }

    // Dictating.

    override fun tap() {
        val microphone = microphone
        if (microphone != null) microphone.stop() else if (!busy) start(holding = false)
    }

    override fun hold(): Boolean {
        if (!busy) start(holding = true)
        return microphone != null
    }

    override fun release() {
        microphone?.stop()
    }

    override fun hide() {
        place.hiddenUntil = System.currentTimeMillis() + ButtonPlace.HIDE_MINUTES * 60_000
    }

    private fun start(holding: Boolean) {
        if (checkSelfPermission(android.Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            return notify("Microphone is off for Yapadoo", "Turn on" to ::openApp)
        }
        val now = Core.askObject("ready")
        vibrates = now.getBoolean("vibrate")
        if (!now.getBoolean("ready")) return notify("Choose a language first", "Open Yapadoo" to ::openApp)
        main.removeCallbacks(endNotice)
        busy = true
        Core.ask("start", front())
        bar.listening(holding)
        buzz(HapticFeedbackConstants.VIRTUAL_KEY)
        lateinit var current: Microphone
        current = Microphone(
            onLevel = { level -> main.post { if (microphone === current) bar.level(level) } },
            onEnd = { problem -> finish(problem) },
        )
        microphone = current
    }

    /** The app that gets the words, because each can have its own style. Null if Android doesn't say. */
    private fun front(): JSONObject? {
        val id = if (Build.VERSION.SDK_INT >= 33) inputMethod?.currentInputEditorInfo?.packageName else focused()?.packageName?.toString()
        // Trying Yapadoo out shouldn't put it on the list.
        if (id == null || id == packageName) return null
        val name = try {
            packageManager.getApplicationLabel(packageManager.getApplicationInfo(id, 0)).toString()
        } catch (_: PackageManager.NameNotFoundException) {
            id
        }
        return JSONObject().put("id", id).put("name", name)
    }

    override fun cancel() {
        microphone?.cancel()
        microphone = null
        busy = false
        Core.ask("cancel")
        if (running) notify("Canceled")
    }

    /** On the microphone's thread, because recognizing the end and asking the other app about its text can take a moment. */
    private fun finish(problem: Problem?) {
        main.post {
            microphone = null
            bar.finishing()
            buzz(HapticFeedbackConstants.VIRTUAL_KEY)
        }
        if (problem != null) Core.ask("cancel")
        conclude { if (problem != null) throw problem else Core.askObject("finish") }
    }

    private fun conclude(hear: () -> JSONObject) {
        val show = try {
            type(hear())
        } catch (problem: Problem) {
            { notify(problem.message!!) }
        }
        main.post {
            // Turned off in the meantime.
            if (!running) return@post
            busy = false
            show()
        }
    }

    /** Returns what to tell the user. */
    private fun type(heard: JSONObject): () -> Unit {
        val text = heard.getString("text")
        if (text.isEmpty()) return { notify("Didn’t hear anything") }
        val inserted = insert(text, heard.getBoolean("spaces"))
            ?: return { notify("No text box to type in", "Copy text" to { copy(text) }) }
        val undo = "Undo" to ::undo
        val level = heard.text("level")
        val other = heard.text("or")
        return {
            typed = inserted
            when {
                level != null -> notify(levelNews(level), undo)
                other != null -> notify("", undo, "Redo in ${heard.text("or_native")}" to { redo(other) })
                else -> notify("", undo)
            }
        }
    }

    private fun redo(language: String) {
        busy = true
        main.removeCallbacks(endNotice)
        bar.finishing()
        Thread {
            conclude {
                val heard = Core.askObject("redo", language)
                if (heard.getString("text").isEmpty()) throw Problem("Didn’t hear any words in that language")
                if (!takeBack(typed)) throw Problem("The text has changed since")
                heard
            }
        }.start()
    }

    private fun undo() {
        Thread {
            val done = takeBack(typed)
            main.post { if (running && !busy) notify(if (done) "Undone" else "The text has changed since") }
        }.start()
    }

    // Typing.

    /** Puts the text at the cursor. Returns exactly what was added, or null if there is nowhere to type. */
    private fun insert(text: String, spaces: Boolean): String? {
        /** With a space in between if the text before the cursor doesn't end with one. */
        fun after(before: Char?) = if (spaces && before != null && !before.isWhitespace()) " $text" else text
        if (Build.VERSION.SDK_INT >= 33) {
            if (!canType()) return null
            val editor = inputMethod?.currentInputConnection ?: return null
            val around = editor.getSurroundingText(1, 0, 0)
            val before = around?.run { this.text.getOrNull(minOf(selectionStart, selectionEnd) - 1) }
            return after(before).also { editor.commitText(it, 1, null) }
        }
        val box = focused() ?: return null
        val old = if (box.isShowingHintText) "" else box.text?.toString().orEmpty()
        val ends = listOf(box.textSelectionStart, box.textSelectionEnd)
        val from = ends.min().takeIf { it in 0..old.length } ?: old.length
        val to = ends.max().coerceIn(from, old.length)
        val new = after(old.getOrNull(from - 1))
        return new.takeIf { replace(box, old.replaceRange(from, to, new), from + new.length) }
    }

    /** Removes what was typed, if it is still right before the cursor. */
    private fun takeBack(text: String): Boolean {
        if (text.isEmpty()) return false
        if (Build.VERSION.SDK_INT >= 33) {
            val editor = inputMethod?.currentInputConnection ?: return false
            val around = editor.getSurroundingText(text.length, 0, 0) ?: return false
            if (around.selectionStart != around.selectionEnd || !around.text.take(around.selectionStart).endsWith(text)) return false
            editor.deleteSurroundingText(text.length, 0)
            return true
        }
        val box = focused() ?: return false
        val old = box.text?.toString().orEmpty()
        val cursor = box.textSelectionEnd
        if (cursor !in text.length..old.length || !old.take(cursor).endsWith(text)) return false
        return replace(box, old.removeRange(cursor - text.length, cursor), cursor - text.length)
    }

    private fun replace(box: AccessibilityNodeInfo, text: String, cursor: Int): Boolean {
        val all = Bundle().apply { putCharSequence(ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, text) }
        if (!box.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, all)) return false
        val place = Bundle().apply {
            putInt(ACTION_ARGUMENT_SELECTION_START_INT, cursor)
            putInt(ACTION_ARGUMENT_SELECTION_END_INT, cursor)
        }
        box.performAction(AccessibilityNodeInfo.ACTION_SET_SELECTION, place)
        return true
    }

    private fun copy(text: String) {
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Dictation", text))
        notify("Copied")
    }

    // Messages.

    private val endNotice = Runnable {
        bar.idle()
        refreshSoon()
    }

    private fun notify(text: String, vararg actions: Pair<String, () -> Unit>) {
        bar.notice(text, actions.asList())
        main.removeCallbacks(endNotice)
        main.postDelayed(endNotice, NOTICE)
    }

    private fun openApp() {
        startActivity(Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        endNotice.run()
    }

    private fun buzz(kind: Int) {
        if (vibrates) bar.buzz(kind)
    }

    companion object {
        /** Whether the user turned it on. */
        @Volatile
        var running = false
            private set

        /** The open app, which wants to know when Android starts this a moment after it. */
        var onRunning: (() -> Unit)? = null
    }
}

private fun isPassword(type: Int): Boolean {
    val variation = type and EditorInfo.TYPE_MASK_VARIATION
    return when (type and EditorInfo.TYPE_MASK_CLASS) {
        EditorInfo.TYPE_CLASS_TEXT -> variation == EditorInfo.TYPE_TEXT_VARIATION_PASSWORD ||
            variation == EditorInfo.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD ||
            variation == EditorInfo.TYPE_TEXT_VARIATION_WEB_PASSWORD
        EditorInfo.TYPE_CLASS_NUMBER -> variation == EditorInfo.TYPE_NUMBER_VARIATION_PASSWORD
        // Not a text box at all.
        EditorInfo.TYPE_NULL -> true
        else -> false
    }
}

private fun levelNews(name: String) = when (name) {
    "Yapper", "Big Yapper", "Storyteller" -> "You’re a $name now"
    "Chatty", "Nonstop", "Unmuted" -> "You’re $name now"
    else -> "You reached $name"
}
