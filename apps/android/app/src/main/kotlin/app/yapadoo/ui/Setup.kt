package app.yapadoo.ui

import android.content.res.Resources
import android.os.Build
import androidx.activity.compose.BackHandler
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.yapadoo.Core
import app.yapadoo.MainActivity
import app.yapadoo.objects
import app.yapadoo.strings

private const val STEPS = 5

/** What has to be done before the first dictation, one thing at a time. */
@Composable
fun Setup(app: MainActivity) {
    var step by rememberSaveable { mutableStateOf(1) }
    val suggested = remember {
        val locales = Resources.getSystem().configuration.locales
        Core.askList("suggest", List(locales.size()) { locales[it].toLanguageTag() }).strings()
    }
    var ticked by rememberSaveable { mutableStateOf(app.state.chosen().ifEmpty { suggested }) }
    val scope = rememberCoroutineScope()
    val getting = remember { Getting(app, scope) }
    BackHandler(step > 1) { step-- }
    // Nobody should have to say that they just turned something on.
    LaunchedEffect(app.hearing) { if (step == 3 && app.hearing) step = 4 }
    LaunchedEffect(app.typing) { if (step == 4 && app.typing) step = 5 }
    Column(Modifier.fillMaxSize()) {
        Row(Modifier.fillMaxWidth().height(56.dp).padding(start = 4.dp, end = 24.dp), Arrangement.spacedBy(6.dp), Alignment.CenterVertically) {
            if (step > 1) Small(Icon.Back, "Back") { step-- } else Space(14)
            for (i in 1..STEPS) Box(Modifier.weight(1f).height(4.dp).background(if (i <= step) colors.accent else colors.empty, CircleShape))
        }
        Crossfade(step, Modifier.weight(1f), tween(180), "step") { now ->
            Column(Modifier.fillMaxSize().padding(horizontal = 24.dp)) {
                when (now) {
                    1 -> Welcome { step = 2 }
                    2 -> Languages(app, suggested, ticked, { ticked = it }) {
                        getting.get(ticked)
                        step = 3
                    }
                    3 -> Permission(
                        Icon.Microphone,
                        "Let Yapadoo hear you",
                        "It listens only after you tap or hold the button, and stops when you’re done. Your voice never leaves this phone.",
                        app.hearing,
                        "Allow the microphone",
                        app::askMicrophone,
                        { step = 4 },
                    )
                    4 -> Permission(
                        Icon.Text,
                        "Let it type for you",
                        "Android calls this Accessibility. Yapadoo uses it to show its button when you’re in a text box, and to put your words there. It looks at nothing else on your screen.",
                        app.typing,
                        "Open Accessibility",
                        app::openAccessibility,
                        { step = 5 },
                    ) { AccessibilityHelp(app) }
                    else -> Practice(app, getting)
                }
            }
        }
    }
}

@Composable
private fun Next(text: String, enabled: Boolean = true, onClick: () -> Unit) =
    Button(text, Modifier.fillMaxWidth().padding(vertical = 16.dp), enabled, primary = true, large = true, onClick = onClick)

@Composable
private fun ColumnScope.Welcome(onNext: () -> Unit) {
    Column(Modifier.weight(1f).fillMaxWidth(), Arrangement.Center, Alignment.CenterHorizontally) {
        Yy(132)
        Gap(40)
        Text("Talk instead of typing", size = 34.sp, weight = FontWeight.SemiBold, align = TextAlign.Center)
        Gap(12)
        Text("In any app, in your language, without internet.", color = colors.soft, size = 17.sp, align = TextAlign.Center)
    }
    Next("Get started", onClick = onNext)
}

@Composable
private fun ColumnScope.Languages(app: MainActivity, suggested: List<String>, ticked: List<String>, onChange: (List<String>) -> Unit, onNext: () -> Unit) {
    Gap(12)
    Title("What do you speak?")
    Soft("Only these are downloaded. You can change them later.", Modifier.padding(top = 6.dp, bottom = 10.dp))
    val languages = remember { app.state.getJSONArray("languages").objects() }
    LanguageList(languages, suggested, ticked, onChange)
    val bytes = remember(ticked) { missing(ticked) }
    Next(if (ticked.isEmpty()) "Choose at least one" else if (bytes == 0L) "Continue" else "Download ${megabytes(bytes)} MB", ticked.isNotEmpty(), onNext)
}

@Composable
private fun ColumnScope.Permission(
    icon: Icon,
    title: String,
    why: String,
    on: Boolean,
    allow: String,
    onAllow: () -> Unit,
    onNext: () -> Unit,
    help: @Composable () -> Unit = {},
) {
    Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
        Gap(32)
        Box(Modifier.size(72.dp).background(colors.tint, CircleShape), Alignment.Center) { Picture(if (on) Icon.Tick else icon, color = colors.onTint, size = 34.dp) }
        Gap(24)
        Title(title)
        Gap(10)
        Text(why, color = colors.soft)
        Gap(16)
        if (!on) help()
    }
    if (on) Next("Continue", onClick = onNext) else Next(allow, onClick = onAllow)
}

@Composable
private fun Progress(getting: Getting) {
    Column(Modifier.fillMaxWidth().clip(Card).background(colors.group).padding(18.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(getting.status.orEmpty(), Modifier.weight(1f), if (getting.failed) colors.danger else colors.soft, 14.sp)
            if (getting.failed) Button("Try again", onClick = getting::again)
        }
        Gap(10)
        Bar(getting.part, colors.empty)
    }
}

@Composable
private fun ColumnScope.Practice(app: MainActivity, getting: Getting) {
    var words by rememberSaveable { mutableStateOf("") }
    val ready = app.state.getBoolean("ready") && !getting.busy
    Column(Modifier.weight(1f).verticalScroll(rememberScrollState())) {
        Gap(12)
        Title(if (words.isEmpty()) "Try it" else "That’s it")
        Text(
            when {
                words.isNotEmpty() -> "It works like this in every app. You can also hold the button while you talk, and drag it where you like it."
                ready -> "Tap the box, then the y above your keyboard. Say something and tap ✓."
                else -> "As soon as your languages are here."
            },
            Modifier.padding(top = 10.dp, bottom = 20.dp),
            colors.soft,
        )
        if (ready) Field(words, "Say anything", lines = 4) { words = it } else Progress(getting)
        Gap(16)
        Check(app.settings.getBoolean("keep_history"), onChange = { app.change("keep_history", it) }) {
            Text("Save my dictations on this phone, so I can find them later", Modifier.weight(1f), size = 14.sp)
        }
    }
    Next("Done", ready) { app.change("set_up", true) }
}

/** Where the switch is, and what to do if Android doesn't let the user turn it on. */
@Composable
fun AccessibilityHelp(app: MainActivity) {
    Soft("In Accessibility, open Yapadoo, which may be under “Downloaded apps” or “Installed apps”, and switch it on.", Modifier.padding(top = 12.dp))
    // Apps that weren't installed from a store need one more step since Android 13.
    if (Build.VERSION.SDK_INT >= 33) {
        Soft(
            "Android says it’s a restricted setting? Open the app info, tap the three dots at the top, and choose “Allow restricted settings”. Then try again.",
            Modifier.padding(top = 12.dp, bottom = 8.dp),
        )
        Button("Open app info", onClick = app::openAppInfo)
    }
}
