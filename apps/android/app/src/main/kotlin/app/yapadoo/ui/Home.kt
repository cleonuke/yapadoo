package app.yapadoo.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.text.format.DateFormat
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.PopupProperties
import app.yapadoo.ButtonPlace
import app.yapadoo.Core
import app.yapadoo.MainActivity
import app.yapadoo.Problem
import app.yapadoo.Updates
import app.yapadoo.objects
import app.yapadoo.strings
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Date
import androidx.compose.ui.window.Popup as Floating

private const val PAGE = 100

/** Something that just happened, and how to undo it. */
private class News(val text: String, val undo: (() -> Unit)? = null)

/** What needs attention, how much was said, and everything that was said. */
@Composable
fun HomeTab(app: MainActivity, getting: Getting, updates: Updates, onProgress: () -> Unit, onOpen: (String) -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var searching by rememberSaveable { mutableStateOf(false) }
    var search by rememberSaveable { mutableStateOf("") }
    var limit by rememberSaveable { mutableStateOf(PAGE) }
    var found by remember { mutableStateOf<JSONObject?>(null) }
    var totals by remember { mutableStateOf<JSONObject?>(null) }
    var problem by remember { mutableStateOf("") }
    var news by remember { mutableStateOf<News?>(null) }
    var editing by remember { mutableStateOf<JSONObject?>(null) }
    val keep = app.settings.getBoolean("keep_history")

    /** Does something with the history and shows what it looks like afterwards. */
    suspend fun update(change: () -> Unit = {}) {
        try {
            withContext(Dispatchers.IO) {
                change()
                val (entries, sums) = Core.askObject("history", JSONObject().put("search", search).put("limit", limit)) to Core.askObject("totals")
                found = entries
                totals = sums
            }
            problem = ""
        } catch (error: Problem) {
            problem = error.message.orEmpty()
        }
    }
    LaunchedEffect(app.visits, search, limit) { update() }
    LaunchedEffect(news) {
        if (news == null) return@LaunchedEffect
        delay(if (news?.undo == null) 2000 else 6000)
        news = null
    }

    Box(Modifier.fillMaxSize()) {
        LazyColumn(Modifier.fillMaxSize().padding(horizontal = 16.dp)) {
            item("top") {
                Row(Modifier.fillMaxWidth().padding(start = 4.dp, top = 12.dp, bottom = 12.dp), verticalAlignment = Alignment.CenterVertically) {
                    Title("Yapadoo", Modifier.weight(1f))
                    Small(Icon.Search, "Search") {
                        searching = !searching
                        search = ""
                    }
                    Small(Icon.Settings, "Settings") { onOpen("settings") }
                }
            }
            item("cards") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    if (searching) {
                        Field(search, "Search history", focus = true) {
                            search = it
                            limit = PAGE
                        }
                    } else {
                        if (updates.version != null) Group { Update(updates) }
                        Trouble(app, getting, onOpen)
                        totals?.let { Words(app, it, onProgress) }
                    }
                }
                if (problem.isNotEmpty()) Text(problem, Modifier.padding(top = 12.dp), colors.danger)
            }
            val now = found ?: return@LazyColumn
            if (now.getInt("total") == 0) {
                if (!searching) item("empty") { Empty(keep) }
                return@LazyColumn
            }
            if (now.getInt("found") == 0) item("nothing") { Soft("No dictation matches that.", Modifier.padding(horizontal = 4.dp, vertical = 24.dp)) }
            val entries = now.getJSONArray("entries").objects()
            val dates = entries.map { day(it.getJSONObject("entry")) }
            items(entries.size) { i ->
                val entry = entries[i].getJSONObject("entry")
                val text = entry.getString("text")
                val (first, last) = (i == 0 || dates[i] != dates[i - 1]) to (i == entries.lastIndex || dates[i] != dates[i + 1])
                Column {
                    if (first) Heading(name(dates[i]))
                    // The dictations of a day look like one card, but only the visible ones are laid out.
                    val (top, bottom) = (if (first) 20.dp else 0.dp) to (if (last) 20.dp else 0.dp)
                    Column(Modifier.clip(RoundedCornerShape(top, top, bottom, bottom)).background(colors.group)) {
                        Said(
                            text,
                            "${DateFormat.getTimeFormat(context).format(Date(entry.getLong("at") * 1000))} · ${entries[i].getString("native")}",
                            onCopy = {
                                copy(context, text)
                                news = News("Copied")
                            },
                            onCorrect = { editing = entry },
                            onDelete = {
                                scope.launch {
                                    update { Core.ask("remove", entry) }
                                    news = News("Deleted") {
                                        news = null
                                        scope.launch { update { Core.ask("restore", entry) } }
                                    }
                                }
                            },
                        )
                        if (!last) Line()
                    }
                }
            }
            if (now.getInt("found") > entries.size) item("more") { Button("Show more", Modifier.padding(top = 12.dp)) { limit += PAGE } }
            item("end") { Gap(88) }
        }
        AnimatedVisibility(news != null, Modifier.align(Alignment.BottomCenter).padding(16.dp), enter = fadeIn(), exit = fadeOut()) {
            // Stays readable while it fades out.
            val shown = remember { news }
            Row(
                Modifier.clip(CircleShape).background(colors.accent).padding(start = 20.dp, end = if (shown?.undo == null) 20.dp else 6.dp).heightIn(min = 48.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(news?.text ?: shown?.text.orEmpty(), Modifier.semantics { liveRegion = LiveRegionMode.Polite }, colors.onAccent, 14.sp, FontWeight.Medium)
                (news ?: shown)?.undo?.let { undo ->
                    Box(Modifier.clip(CircleShape).clickable(role = Role.Button, onClick = undo).padding(horizontal = 16.dp, vertical = 12.dp)) {
                        Text("Undo", color = colors.onAccent, size = 14.sp, weight = FontWeight.Bold)
                    }
                }
            }
        }
    }

    editing?.let { entry ->
        Correct(entry.getString("text"), { editing = null }) { text ->
            editing = null
            scope.launch {
                update {
                    val words = Core.askList("correct", JSONObject().put("entry", entry).put("text", text)).strings()
                    news = News(if (words.isEmpty()) "Saved" else "Learned ${words.joinToString(", ") { "“$it”" }}")
                }
            }
        }
    }
}

/** What keeps Yapadoo from working, with the way to fix it. */
@Composable
private fun Trouble(app: MainActivity, getting: Getting, onOpen: (String) -> Unit) {
    val context = LocalContext.current
    val place = remember { ButtonPlace(context) }
    var hidden by remember(app.visits) { mutableStateOf(place.hiddenUntil) }
    when {
        !app.typing -> {
            Notice(Icon.Text, "Yapadoo can’t type", "Turn on Accessibility, so that the button shows and your words get typed.", "Turn on", app::openAccessibility)
            AccessibilityHelp(app)
        }
        !app.hearing -> Notice(Icon.Microphone, "Yapadoo can’t hear you", "It needs the microphone while you talk.", "Turn on", app::askMicrophone)
        getting.status != null -> Notice(Icon.Language, "Languages", getting.status.orEmpty(), if (getting.failed) "Try again" else null, getting::again)
        !app.state.getBoolean("ready") -> Notice(Icon.Language, "No language yet", "Choose what you speak.", "Choose") { onOpen("settings/languages") }
        hidden > 0 -> Notice(Icon.Button, "The button is hidden", "It comes back at ${DateFormat.getTimeFormat(context).format(Date(hidden))}.", "Show now") {
            place.hiddenUntil = 0
            hidden = 0
        }
    }
}

@Composable
private fun Notice(icon: Icon, title: String, why: String, fix: String?, onFix: () -> Unit) {
    Column(Modifier.fillMaxWidth().clip(Card).background(colors.tint).padding(18.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            Picture(icon, color = colors.onTint)
            Column {
                Text(title, color = colors.onTint, weight = FontWeight.SemiBold)
                Text(why, color = colors.onTint, size = 14.sp)
            }
        }
        if (fix != null) Button(fix, Modifier.padding(start = 38.dp, top = 8.dp), primary = true, onClick = onFix)
    }
}

/** The level, and how much was said so far. Opens the details. */
@Composable
private fun Words(app: MainActivity, totals: JSONObject, onClick: () -> Unit) {
    val words = totals.getLong("words")
    if (words == 0L) return
    val stats = listOf(number(words) to "words", duration(saved(words)) to "saved", number(streak(totals.getJSONObject("days")).toLong()) to "day streak")
    val quiet = colors.onTint.copy(alpha = .75f)
    val faint = colors.onTint.copy(alpha = .15f)
    Column(Modifier.fillMaxWidth().clip(Card).background(colors.tint).clickable(role = Role.Button, onClick = onClick).padding(18.dp)) {
        if (app.settings.getBoolean("levels")) {
            val levels = levels(app)
            val level = totals.getInt("level")
            val next = levels.getOrNull(level + 1)
            val part = part(levels, level, words)
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.CenterVertically) {
                Filling(part, 60, Modifier)
                Column(Modifier.weight(1f)) {
                    Text("Level ${level + 1}", color = quiet, size = 13.sp)
                    Text(levels[level].name, color = colors.onTint, size = 24.sp, weight = FontWeight.SemiBold)
                    Text(if (next == null) "The top level" else "${number(next.from - words)} words to ${next.name}", color = quiet, size = 13.sp)
                }
            }
            Gap(14)
            Bar(part, faint)
            Gap(16)
        }
        Row(Modifier.height(IntrinsicSize.Min), Arrangement.spacedBy(14.dp)) {
            stats.forEachIndexed { i, (value, label) ->
                if (i > 0) Box(Modifier.width(1.dp).fillMaxHeight().background(faint))
                Column(Modifier.weight(1f)) {
                    Text(value, color = colors.onTint, size = 20.sp, weight = FontWeight.SemiBold, lines = 1)
                    Text(label, color = quiet, size = 13.sp)
                }
            }
        }
    }
}

@Composable
private fun Empty(keep: Boolean) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 56.dp), Arrangement.spacedBy(10.dp), Alignment.CenterHorizontally) {
        if (keep) {
            Yy(72)
            Gap(4)
            Text("Say something", size = 22.sp, weight = FontWeight.SemiBold)
            Soft("Tap a text box in any app, then the y above your keyboard. What you say shows up here.", align = TextAlign.Center)
        } else {
            Text("History is off", size = 22.sp, weight = FontWeight.SemiBold)
            Soft("Your words are typed and then forgotten. Only how many there were is kept.", align = TextAlign.Center)
        }
    }
}

/** One dictation. A tap copies it, because that is what people come back for. */
@Composable
private fun Said(text: String, about: String, onCopy: () -> Unit, onCorrect: () -> Unit, onDelete: () -> Unit) {
    var open by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth().clickable(onClickLabel = "Copy", onClick = onCopy).padding(start = 18.dp, top = 12.dp, bottom = 12.dp, end = 2.dp)) {
        Column(Modifier.weight(1f), Arrangement.spacedBy(4.dp)) {
            Text(text)
            Text(about, color = colors.soft, size = 13.sp)
        }
        Box {
            Small(Icon.More, "More", color = colors.soft, size = 20.dp) { open = true }
            if (open) {
                Floating(Alignment.TopEnd, onDismissRequest = { open = false }, properties = PopupProperties(focusable = true)) {
                    Column(Modifier.padding(4.dp).width(180.dp).clip(Card).background(colors.group).border(1.dp, colors.empty, Card).padding(vertical = 6.dp)) {
                        for ((name, action) in listOf("Copy" to onCopy, "Edit" to onCorrect, "Delete" to onDelete)) {
                            Box(
                                Modifier.fillMaxWidth().clickable(role = Role.Button) {
                                    open = false
                                    action()
                                }.padding(horizontal = 18.dp, vertical = 13.dp),
                            ) { Text(name, color = if (action === onDelete) colors.danger else colors.text) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Correct(before: String, onClose: () -> Unit, onSave: (String) -> Unit) {
    var text by remember { mutableStateOf(before) }
    Popup("Edit", onClose, {
        Button("Cancel", onClick = onClose)
        Button("Save", enabled = text.isNotBlank() && text != before, primary = true) { onSave(text.trim()) }
    }) {
        Soft("Fix what Yapadoo misheard, and it learns the right words.", Modifier.padding(bottom = 12.dp))
        Field(text, "What you said", lines = 3) { text = it }
    }
}

private fun copy(context: Context, text: String) =
    context.getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Dictation", text))

private fun day(entry: JSONObject): LocalDate = Instant.ofEpochSecond(entry.getLong("at")).atZone(ZoneId.systemDefault()).toLocalDate()

private fun name(day: LocalDate): String {
    val today = LocalDate.now()
    return when {
        day == today -> "Today"
        day == today.minusDays(1) -> "Yesterday"
        day > today.minusDays(7) -> day.format(DateTimeFormatter.ofPattern("EEEE"))
        else -> day.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.LONG))
    }
}
