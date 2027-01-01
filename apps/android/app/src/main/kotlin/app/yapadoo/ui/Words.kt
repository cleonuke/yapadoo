package app.yapadoo.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import app.yapadoo.Core
import app.yapadoo.MainActivity
import app.yapadoo.objects
import app.yapadoo.strings
import org.json.JSONArray
import org.json.JSONObject

/** The words Yapadoo listens for, and the ones it learned. */
@Composable
fun WordsTab(app: MainActivity) {
    val words = app.settings.getJSONArray("words").strings()
    var draft by remember { mutableStateOf("") }
    fun save(all: List<String>) = app.change("words", JSONArray(all))
    fun add() {
        val word = draft.trim().replace(Regex("\\s+"), " ")
        if (word.isNotEmpty() && word !in words) save(words + word)
        draft = ""
    }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) {
        Title("Dictionary", Modifier.padding(start = 4.dp, top = 16.dp, bottom = 8.dp))
        Soft("Names and terms Yapadoo should listen for.", Modifier.padding(start = 4.dp, bottom = 16.dp))
        Row(Modifier.fillMaxWidth(), Arrangement.spacedBy(8.dp), Alignment.CenterVertically) {
            Field(draft, "New word", Modifier.weight(1f), onDone = ::add) { draft = it }
            Button("Add", enabled = draft.isNotBlank(), primary = true, large = true, onClick = ::add)
        }
        if (words.isNotEmpty()) {
            Heading("Your words")
            Group {
                words.forEachIndexed { i, word ->
                    if (i > 0) Line()
                    Entry(word) { Small(Icon.Close, "Remove $word", color = colors.soft, size = 18.dp) { save(words - word) } }
                }
            }
        }
        Learned(app)
        Gap(24)
    }
}

@Composable
private fun Learned(app: MainActivity) {
    var forgotten by remember { mutableStateOf(0) }
    val all = remember(app.visits, forgotten) { Core.askList("learned").objects() }
    Heading("Learned from you")
    Group {
        if (all.isEmpty()) {
            Entry("Nothing yet", "When a word comes out wrong, choose ⋮ and “Edit” next to it on Home. Yapadoo remembers.")
        }
        all.forEachIndexed { i, item ->
            val lesson: JSONObject = item.getJSONObject("lesson")
            val (heard, meant) = lesson.getString("heard") to lesson.getString("meant")
            if (i > 0) Line()
            Entry(meant, if (item.getBoolean("replaces")) "Heard as “$heard”" else "Not replaced yet, because you also say “$heard”") {
                Small(Icon.Close, "Forget $meant, heard as $heard", color = colors.soft, size = 18.dp) {
                    Core.ask("forget", lesson)
                    forgotten++
                }
            }
        }
    }
}
