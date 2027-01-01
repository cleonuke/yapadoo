package app.yapadoo.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.yapadoo.MainActivity
import app.yapadoo.Updates

private val TABS = listOf("Home" to Icon.Home, "Dictionary" to Icon.Words, "Progress" to Icon.Chart)

/** A screen on top of the tabs is named in [page], and the one it came from before the slash. */
@Composable
fun Main(app: MainActivity) {
    var tab by rememberSaveable { mutableStateOf("Home") }
    var page by rememberSaveable { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    val getting = remember { Getting(app, scope) }
    val updates = remember { Updates(app, scope) }
    LaunchedEffect(app.visits) { updates.checkDaily() }
    LaunchedEffect(Unit) { if (app.settings.getBoolean("check_updates")) app.askNotifications() }
    LaunchedEffect(app.updateTaps) {
        if (app.updateTaps > 0) {
            page = ""
            tab = "Home"
        }
    }
    fun back() {
        page = page.substringBeforeLast('/', "")
    }
    BackHandler(tab != "Home") { tab = "Home" }
    BackHandler(page.isNotEmpty(), ::back)
    Crossfade(page.ifEmpty { tab }, animationSpec = tween(140), label = "screen") { screen ->
        when (screen) {
            "settings" -> SettingsPage(app, ::back) { page = "settings/$it" }
            "settings/languages" -> LanguagesPage(app, getting, ::back)
            "settings/button" -> ButtonPage(app, ::back)
            "settings/styles" -> StylesPage(app, ::back)
            "settings/post" -> PostPage(app, ::back)
            "settings/history" -> HistoryPage(app, ::back)
            "settings/about" -> AboutPage(app, updates, ::back)
            else -> Column(Modifier.fillMaxSize()) {
                Box(Modifier.weight(1f)) {
                    when (screen) {
                        "Dictionary" -> WordsTab(app)
                        "Progress" -> ProgressTab(app)
                        else -> HomeTab(app, getting, updates, { tab = "Progress" }) { page = it }
                    }
                }
                // While typing, the room is worth more than the tabs.
                if (WindowInsets.ime.getBottom(LocalDensity.current) == 0) Tabs(screen) { tab = it }
            }
        }
    }
}

@Composable
private fun Tabs(chosen: String, onChoose: (String) -> Unit) {
    Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp).selectableGroup()) {
        for ((name, icon) in TABS) {
            val on = name == chosen
            Column(
                Modifier.weight(1f).clip(Card).selectable(on, role = Role.Tab) { onChoose(name) }.padding(vertical = 6.dp),
                Arrangement.spacedBy(3.dp),
                Alignment.CenterHorizontally,
            ) {
                Box(Modifier.height(32.dp).then(if (on) Modifier.background(colors.tint, CircleShape) else Modifier).padding(horizontal = 20.dp), Alignment.Center) {
                    Picture(icon, color = if (on) colors.onTint else colors.soft, size = 22.dp)
                }
                Text(name, color = if (on) colors.text else colors.soft, size = 12.sp, weight = FontWeight.Medium)
            }
        }
    }
}
