package app.yapadoo.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import app.yapadoo.Core
import app.yapadoo.MainActivity
import app.yapadoo.objects
import org.json.JSONObject

/** How texts are written, for each group of apps. */
@Composable
fun StylesPage(app: MainActivity, onBack: () -> Unit) = Page("Styles", onBack) {
    var all by remember(app.visits) { mutableStateOf(Core.askObject("styles")) }
    var chosen by rememberSaveable { mutableStateOf("personal") }
    var moving by remember { mutableStateOf<JSONObject?>(null) }
    fun change(method: String, vararg what: Pair<String, String>) {
        Core.ask(method, JSONObject(mapOf(*what)))
        all = Core.askObject("styles")
    }

    val groups = all.getJSONArray("groups").objects()
    val names = groups.map { it.getString("id") to it.getString("name") }
    val group = groups.first { it.getString("id") == chosen }
    Soft("Styles change capitals and punctuation, never your words.", Modifier.padding(start = 4.dp, bottom = 16.dp))
    Choices(names, chosen) { chosen = it }
    Gap(16)
    Group {
        all.getJSONArray("styles").objects().forEachIndexed { i, style ->
            val id = style.getString("id")
            if (i > 0) Line()
            Choice(style.getString("name"), style.getString("example"), id == group.getString("style")) { change("style", "group" to chosen, "style" to id) }
        }
    }
    Heading("Apps")
    val apps = group.getJSONArray("apps").objects()
    Group {
        if (apps.isEmpty()) Entry("No apps yet", "An app shows up here after you dictate into it.")
        apps.forEachIndexed { i, used ->
            if (i > 0) Line()
            Entry(used.getString("name")) { Plain("Move…", "Move ${used.getString("name")}") { moving = used } }
        }
    }
    moving?.let { used ->
        Popup("Move ${used.getString("name")} to", { moving = null }, { Button("Cancel") { moving = null } }) {
            for ((id, name) in names) {
                Choice(name, null, id == chosen) {
                    change("move", "app" to used.getString("id"), "group" to id)
                    moving = null
                }
            }
        }
    }
}

@Composable
private fun Choice(name: String, example: String?, on: Boolean, onChoose: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().selectable(on, role = Role.RadioButton, onClick = onChoose).padding(horizontal = 18.dp, vertical = 14.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(name)
            if (example != null) Soft(example, Modifier.padding(top = 2.dp))
        }
        Box(Modifier.size(22.dp)) { if (on) Picture(Icon.Tick, color = colors.accent, size = 22.dp) }
    }
}

/** What is tidied before the text is typed. */
@Composable
fun PostPage(app: MainActivity, onBack: () -> Unit) = Page("Post-processing", onBack) {
    val post = app.settings.getJSONObject("post")
    fun change(name: String, on: Boolean) {
        Core.ask("tidy", JSONObject(post.toString()).put(name, on))
        app.refresh()
    }
    Soft("Yapadoo tidies your words before it types them. It never rewrites them.", Modifier.padding(start = 4.dp, bottom = 16.dp))
    Group {
        Switch("Leave out filler words", "Um and uh, in English and Bangla", post.getBoolean("fillers")) { change("fillers", it) }
        Line()
        Switch("Leave out repeated words", "“The the” becomes “the”, in English", post.getBoolean("repeats")) { change("repeats", it) }
        Line()
        Switch("Spoken commands", "Say “new line” or “new paragraph”, in English or Bangla", post.getBoolean("commands")) { change("commands", it) }
    }
}
