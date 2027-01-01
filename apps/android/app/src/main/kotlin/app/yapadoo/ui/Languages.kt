package app.yapadoo.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.yapadoo.Core
import app.yapadoo.MainActivity
import app.yapadoo.Problem
import app.yapadoo.download
import app.yapadoo.objects
import app.yapadoo.strings
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONObject
import kotlin.math.ceil

/** Shown first when nothing says which languages the user speaks. */
private val COMMON = "en bn ar zh-Hans fr de hi id ja ko pt es ta tr ur vi".split(" ")

fun megabytes(bytes: Long) = ceil(bytes / 1e6).toLong()

fun JSONObject.chosen() = getJSONObject("settings").getJSONArray("languages").strings()

/** What still has to be downloaded for these languages. */
fun missing(codes: List<String>) = if (codes.isEmpty()) 0 else Core.askList("missing", codes).objects().sumOf { it.getLong("bytes") }

/** Downloads languages and switches to them. Lives as long as the activity, so that screens can change meanwhile. */
class Getting(private val app: MainActivity, private val scope: CoroutineScope) {
    var status by mutableStateOf<String?>(null)
        private set
    var failed by mutableStateOf(false)
        private set
    var part by mutableStateOf(0f)
        private set
    private var wanted = emptyList<String>()
    val busy get() = status != null && !failed

    fun get(codes: List<String>) {
        wanted = codes
        // The loop below notices.
        if (busy) return
        status = "Downloading…"
        failed = false
        scope.launch {
            try {
                do {
                    val now = wanted
                    withContext(Dispatchers.IO) {
                        download(now) { done, total ->
                            part = if (total == 0L) 1f else done.toFloat() / total
                            status = "Downloading, ${done / 1_000_000} of ${megabytes(total)} MB"
                        }
                        Core.ask("choose", now)
                    }
                } while (now != wanted)
                status = null
            } catch (problem: Problem) {
                status = problem.message
                failed = true
            }
            app.refresh()
        }
    }

    fun again() = get(wanted)
}

/** Languages to tick, with a search box. [first] come first. */
@Composable
fun ColumnScope.LanguageList(languages: List<JSONObject>, first: List<String>, ticked: List<String>, onChange: (List<String>) -> Unit) {
    var search by remember { mutableStateOf("") }
    val sorted = remember(languages, first) {
        val order = first + COMMON
        languages.sortedBy { l -> order.indexOf(l.getString("code")).let { if (it < 0) order.size else it } }
    }
    val found = sorted.filter { l -> listOf("name", "native").any { l.getString(it).contains(search.trim(), ignoreCase = true) } }
    Field(search, "Search languages", Modifier.padding(vertical = 8.dp)) { search = it }
    if (found.isEmpty()) Soft("No match. Check the spelling, or try the English name.", Modifier.padding(vertical = 12.dp))
    LazyColumn(Modifier.weight(1f)) {
        items(found, { it.getString("code") }) { l ->
            val code = l.getString("code")
            Column {
                Check(code in ticked, onChange = { on -> onChange(if (on) ticked + code else ticked - code) }) {
                    Text(l.getString("native"), Modifier.weight(1f))
                    if (l.getString("name") != l.getString("native")) Soft(l.getString("name"))
                }
                Line()
            }
        }
    }
}
