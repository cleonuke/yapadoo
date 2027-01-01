package app.yapadoo.ui

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.yapadoo.BuildConfig
import app.yapadoo.ButtonPlace
import app.yapadoo.Core
import app.yapadoo.Logo
import app.yapadoo.MainActivity
import app.yapadoo.Updates
import app.yapadoo.objects
import app.yapadoo.text
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private val LOOKS = listOf("system" to "System", "light" to "Light", "dark" to "Dark")

/** A screen with a title, a way back, and room to scroll. */
@Composable
fun Page(title: String, onBack: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxSize()) {
        Top(title, onBack)
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) {
            Gap(8)
            content()
            Gap(24)
        }
    }
}

@Composable
fun SettingsPage(app: MainActivity, onBack: () -> Unit, onOpen: (String) -> Unit) = Page("Settings", onBack) {
    val names = app.state.chosen().let { codes -> app.state.getJSONArray("languages").objects().filter { it.getString("code") in codes } }
    Group {
        Open("Languages", names.joinToString(", ") { it.getString("native") }.takeIf { names.size < 3 } ?: "${names.size}", Icon.Language) { onOpen("languages") }
        Line()
        Open("Floating button", icon = Icon.Button) { onOpen("button") }
        Line()
        Open("Styles", icon = Icon.Styles) { onOpen("styles") }
        Line()
        Open("Post-processing", icon = Icon.Tidy) { onOpen("post") }
        Line()
        Open("History", if (app.settings.getBoolean("keep_history")) "On" else "Off", Icon.History) { onOpen("history") }
    }
    Heading("Appearance")
    Choices(LOOKS, app.settings.getString("look")) { app.change("look", it) }
    Gap(20)
    Group {
        Switch("Levels", "Level up as you dictate more words", app.settings.getBoolean("levels"), icon = Icon.Levels) { app.change("levels", it) }
    }
    Gap(20)
    Group { Open("About", BuildConfig.VERSION_NAME, Icon.About) { onOpen("about") } }
}

@Composable
fun ButtonPage(app: MainActivity, onBack: () -> Unit) = Page("Floating button", onBack) {
    val context = LocalContext.current
    val place = remember { ButtonPlace(context) }
    var size by remember { mutableStateOf(place.size) }
    var shrinks by remember { mutableStateOf(place.shrinks) }
    Box(Modifier.fillMaxWidth().height(132.dp).clip(Card).background(colors.group), Alignment.Center) {
        Canvas(Modifier.size(size.dp).background(Color(0xffcdb8ff), CircleShape)) {
            val scale = this.size.height * .56f / Logo.HEIGHT
            val paint = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply { color = 0xff2b1259.toInt() }
            val canvas = drawContext.canvas.nativeCanvas
            canvas.save()
            canvas.translate((this.size.width - Logo.WIDTH * scale) / 2, (this.size.height - Logo.HEIGHT * scale) / 2)
            canvas.scale(scale, scale)
            Logo.draw(canvas, paint)
            canvas.restore()
        }
    }
    Heading("Size")
    Choices(ButtonPlace.SIZES.zip(listOf("Small", "Medium", "Large", "Huge")), size) {
        size = it
        place.size = it
    }
    Gap(20)
    Group {
        Switch("Shrink when not in use", "After five seconds, so that it covers less", shrinks) {
            shrinks = it
            place.shrinks = it
        }
        Line()
        Switch("Vibrate", "When listening starts and stops", app.settings.getBoolean("vibrate")) { app.change("vibrate", it) }
    }
    Heading("How to use it")
    Group {
        Entry("Tap", "Talk as long as you like. ✓ types it, ✕ throws it away.")
        Line()
        Entry("Hold", "Talk while you hold it. Let go and it’s typed.")
        Line()
        Entry("Drag", "Put it where you like, left or right.")
        Line()
        Entry("Drag to the bottom", "Hides it for ${ButtonPlace.HIDE_MINUTES} minutes.")
    }
}

@Composable
fun HistoryPage(app: MainActivity, onBack: () -> Unit) = Page("History", onBack) {
    val scope = rememberCoroutineScope()
    var asking by remember { mutableStateOf("") }
    var cleared by remember { mutableStateOf(false) }
    var problem by remember { mutableStateOf("") }
    Group {
        Switch("Save my history", "Only on this phone", app.settings.getBoolean("keep_history")) { on ->
            if (on) app.change("keep_history", true) else asking = "off"
        }
    }
    Gap(16)
    Button(if (cleared) "History cleared" else "Clear history", enabled = !cleared, danger = true) { asking = "clear" }
    if (problem.isNotEmpty()) Text(problem, color = colors.danger)

    fun clear() {
        scope.launch {
            try {
                withContext(Dispatchers.IO) { Core.ask("clear") }
                cleared = true
            } catch (error: app.yapadoo.Problem) {
                problem = error.message.orEmpty()
            }
        }
    }
    if (asking == "clear") {
        Popup("Clear your history?", { asking = "" }, {
            Button("Cancel") { asking = "" }
            Button("Clear", danger = true) {
                asking = ""
                clear()
            }
        }) { Soft("This deletes your dictations and your most used words. You can’t undo it. Your level stays.") }
    }
    if (asking == "off") {
        Popup("Turn off history?", { asking = "" }, {
            Button("Delete them", danger = true) {
                asking = ""
                app.change("keep_history", false)
                clear()
            }
            Button("Keep them", primary = true) {
                asking = ""
                app.change("keep_history", false)
            }
        }) { Soft("New dictations won’t be saved. What should happen to the ones you already have?") }
    }
}

@Composable
fun AboutPage(app: MainActivity, updates: Updates, onBack: () -> Unit) = Page("About", onBack) {
    val context = LocalContext.current
    var licenses by remember { mutableStateOf(false) }
    Column(Modifier.fillMaxWidth().padding(vertical = 20.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Yy(72)
        Gap(12)
        Text("Yapadoo", size = 24.sp, weight = FontWeight.SemiBold)
        Soft("Version ${BuildConfig.VERSION_NAME}")
    }
    Group {
        if (updates.possible) {
            Update(updates)
            Line()
            Switch("Check for updates every day", "And tell me when one is out", app.settings.getBoolean("check_updates")) {
                app.change("check_updates", it)
                if (it) app.askNotifications(again = true)
            }
        } else {
            Entry("Updates", if (BuildConfig.UPDATES.isEmpty()) "This is a test version, which can’t update itself" else "They come from your app store")
        }
    }
    Gap(12)
    Group {
        Open("Source code") { open(context, "https://github.com/cleonuke/yapadoo") }
        Line()
        Open("Licenses") { licenses = true }
    }
    Soft(
        "Free software under the GNU General Public License, version 3, without any warranty. You may share and change it under that license.",
        Modifier.padding(horizontal = 4.dp, vertical = 16.dp),
    )
    if (licenses) {
        // Lines, because one text this long is slow to lay out.
        val lines = remember { app.assets.open("licenses.txt").bufferedReader().readLines() }
        Popup("Licenses", { licenses = false }, { Button("Done", primary = true) { licenses = false } }) {
            LazyColumn(Modifier.weight(1f)) {
                item {
                    Soft("Copyright © 2026–2027 CleoNuke and the Yapadoo contributors. Based on Yapadoo by CleoNuke, https://github.com/cleonuke/yapadoo")
                    Soft(
                        "Includes TinyASR, Jetpack Compose and Kotlin (Apache License 2.0) and the Silero VAD model (MIT License).",
                        Modifier.padding(vertical = 8.dp),
                    )
                }
                items(lines) { Soft(it) }
            }
        }
    }
}

private fun open(context: Context, page: String) {
    // A phone without a browser has nothing to open it with.
    runCatching { context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(page))) }
}

/** The new version, or whether there is one. */
@Composable
fun Update(updates: Updates) {
    val new = updates.version
    Entry(if (new != null) "Yapadoo $new is out" else "Updates", updates.status) {
        if (new != null) Button("Update now", enabled = !updates.busy, primary = true, onClick = updates::install)
        else Button("Check for updates", enabled = !updates.busy) { updates.check() }
    }
}

@Composable
fun LanguagesPage(app: MainActivity, getting: Getting, onBack: () -> Unit) = Page("Languages", onBack) {
    val all = remember { app.state.getJSONArray("languages").objects() }
    val chosen = app.state.chosen()
    val only = app.settings.text("only")
    val one = chosen.size < 2
    var adding by remember { mutableStateOf(false) }
    Group {
        chosen.forEachIndexed { i, code ->
            val l = all.first { it.getString("code") == code }
            val size = "${megabytes(l.getLong("bytes"))} MB"
            if (i > 0) Line()
            Entry(l.getString("native"), if (l.getString("name") == l.getString("native")) size else "${l.getString("name")}, $size") {
                if (!one && !getting.busy) {
                    Small(Icon.Close, "Remove ${l.getString("name")}", color = colors.soft, size = 18.dp) { getting.get(chosen - code) }
                }
            }
        }
        getting.status?.let { status ->
            Line()
            Entry(status) { if (getting.failed) Button("Try again", onClick = getting::again) }
        }
    }
    Gap(10)
    Button("Add a language", Modifier.fillMaxWidth(), enabled = !getting.busy, large = true) { adding = true }
    Heading("Detection")
    Group {
        Switch(
            "Detect which one I’m speaking",
            when {
                one -> "Needs two or more languages"
                only == null -> "Works best when you talk for two seconds or more"
                else -> "Choose the one to listen for"
            },
            !one && only == null,
            !one,
        ) { app.change("only", if (it) null else chosen.first()) }
        if (!one && only != null) {
            for (code in chosen) {
                Line()
                Entry(all.first { it.getString("code") == code }.getString("native"), modifier = Modifier.selectable(code == only, role = Role.RadioButton) { app.change("only", code) }) {
                    if (code == only) Picture(Icon.Tick, color = colors.accent)
                }
            }
        }
    }
    if (adding) {
        var ticked by remember { mutableStateOf(emptyList<String>()) }
        val bytes = remember(ticked) { missing(ticked) }
        Popup("Add a language", { adding = false }, {
            Button("Cancel") { adding = false }
            Button(if (bytes > 0) "Download ${megabytes(bytes)} MB" else "Add", enabled = ticked.isNotEmpty(), primary = true) {
                adding = false
                getting.get(chosen + ticked)
            }
        }) { LanguageList(all.filter { it.getString("code") !in chosen }, emptyList(), ticked) { ticked = it } }
    }
}
