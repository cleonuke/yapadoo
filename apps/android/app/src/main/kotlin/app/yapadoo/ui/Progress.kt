package app.yapadoo.ui

import android.content.ClipData
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.Typeface
import android.icu.text.NumberFormat
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.FileProvider
import app.yapadoo.Core
import app.yapadoo.Logo
import app.yapadoo.MainActivity
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.io.File
import java.time.LocalDate
import java.time.format.TextStyle
import java.util.Locale
import kotlin.math.roundToInt

private const val TYPING = 40.0
private const val SPEAKING = 150.0

fun number(n: Long): String = NumberFormat.getInstance().format(n)

class Level(val name: String, val from: Long)

fun levels(app: MainActivity): List<Level> =
    app.state.getJSONArray("levels").let { all -> List(all.length()) { all.getJSONArray(it).run { Level(getString(0), getLong(1)) } } }

/** How far it is from this level to the next. */
fun part(levels: List<Level>, level: Int, words: Long): Float {
    val next = levels.getOrNull(level + 1) ?: return 1f
    return (words - levels[level].from).toFloat() / (next.from - levels[level].from)
}

/** In minutes. */
fun saved(words: Long) = words / TYPING - words / SPEAKING

/** How many days in a row something was said. Today still counts as possible. */
fun streak(days: JSONObject): Int {
    val today = LocalDate.now()
    val first = if (days.optLong(today.toString()) > 0) today else today.minusDays(1)
    return generateSequence(first) { it.minusDays(1) }.takeWhile { days.optLong(it.toString()) > 0 }.count()
}

@Composable
fun Bar(part: Float, empty: Color, modifier: Modifier = Modifier) {
    Box(modifier.fillMaxWidth().height(6.dp).background(empty, CircleShape)) {
        Box(Modifier.fillMaxWidth(part.coerceIn(0f, 1f)).fillMaxHeight().background(colors.accent, CircleShape))
    }
}

/** The y of the logo. */
@Composable
fun Yy(height: Int, modifier: Modifier = Modifier) = Filling(1f, height, modifier)

@Composable
fun ProgressTab(app: MainActivity) {
    val found by produceState<Result<JSONObject>?>(null, app.visits) {
        value = withContext(Dispatchers.IO) { runCatching { Core.askObject("progress") } }
    }
    var open by rememberSaveable { mutableStateOf("") }
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp)) {
        Title("Progress", Modifier.padding(start = 4.dp, top = 16.dp, bottom = 16.dp))
        val progress = found?.getOrElse {
            Text(it.message.orEmpty(), color = colors.danger)
            return@Column
        } ?: return@Column
        val words = progress.getLong("words")
        val days = progress.getJSONObject("days")
        val favorites = progress.getJSONArray("favorites").let { all -> List(all.length()) { all.getJSONArray(it).run { getString(0) to getLong(1) } } }
        val levels = remember { levels(app) }
        val level = progress.getInt("level")

        if (app.settings.getBoolean("levels")) {
            val next = levels.getOrNull(level + 1)
            val part = part(levels, level, words)
            Column(Modifier.fillMaxWidth().clip(Card).background(colors.tint).padding(20.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(20.dp), verticalAlignment = Alignment.CenterVertically) {
                    val towards = if (next == null) "" else ", ${(part * 100).roundToInt()} percent of the way to the next one"
                    Filling(part, 104, Modifier.semantics { contentDescription = "Level ${level + 1}$towards"; role = Role.Image })
                    Column {
                        Text("Level ${level + 1}", color = colors.onTint, size = 14.sp)
                        Text(levels[level].name, color = colors.onTint, size = 30.sp, weight = FontWeight.SemiBold)
                        Text(if (next == null) "The top level" else "${number(next.from - words)} words to ${next.name}", color = colors.onTint, size = 14.sp)
                    }
                }
                Row(Modifier.padding(top = 16.dp), Arrangement.spacedBy(8.dp)) {
                    Button("Share", primary = true) { open = "share" }
                    Plain("All levels", strong = true) { open = "levels" }
                }
            }
            Gap(10)
        }
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Stat(number(words), "words so far", Modifier.weight(1f))
            Stat(duration(saved(words)), "saved, roughly", Modifier.weight(1f))
        }
        Gap(10)
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            val streak = streak(days)
            Stat(if (streak == 1) "1 day" else "$streak days", "in a row", Modifier.weight(1f))
            Stat(number(days.keys().asSequence().maxOfOrNull { days.getLong(it) } ?: 0), "on your best day", Modifier.weight(1f))
        }
        Heading("Last seven days")
        Group { Week(days) }
        Heading("Most used words")
        Group {
            if (favorites.isEmpty()) {
                val keep = app.settings.getBoolean("keep_history")
                Entry("Nothing yet", if (keep) "They show up after a few dictations." else "These come from your history, which is off.")
            } else {
                Column(Modifier.padding(18.dp), Arrangement.spacedBy(14.dp)) {
                    for ((word, count) in favorites) {
                        Column {
                            Row(Modifier.fillMaxWidth().padding(bottom = 6.dp), Arrangement.SpaceBetween) {
                                Text(word)
                                Soft(number(count))
                            }
                            Bar(count.toFloat() / favorites.first().second, colors.empty)
                        }
                    }
                }
            }
        }
        Soft(
            (if (favorites.isEmpty()) "" else "Common words like “the” and “and” are left out. ") +
                "Time saved assumes that you type 40 words a minute.",
            Modifier.padding(start = 4.dp, top = 16.dp, bottom = 24.dp),
        )
        when (open) {
            "levels" -> AllLevels(levels, level) { open = "" }
            "share" -> Share(levels[level].name, words, favorites.take(3).map { it.first }) { open = "" }
        }
    }
}

@Composable
private fun Stat(value: String, label: String, modifier: Modifier) {
    Column(modifier.clip(Card).background(colors.group).padding(18.dp)) {
        Text(value, size = 24.sp, weight = FontWeight.SemiBold, lines = 1)
        Soft(label)
    }
}

@Composable
private fun Week(days: JSONObject) {
    val today = LocalDate.now()
    val week = (6L downTo 0L).map { today.minusDays(it) }
    val most = week.maxOf { days.optLong(it.toString()) }.coerceAtLeast(1)
    Row(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 18.dp), Arrangement.spacedBy(8.dp), Alignment.Bottom) {
        for (day in week) {
            val words = days.optLong(day.toString())
            val name = day.dayOfWeek.getDisplayName(TextStyle.FULL, Locale.ENGLISH)
            Column(
                Modifier.weight(1f).clearAndSetSemantics { contentDescription = "$name, ${number(words)} words" },
                Arrangement.spacedBy(6.dp),
                Alignment.CenterHorizontally,
            ) {
                Text(if (words > 0) number(words) else "", color = colors.soft, size = 12.sp, lines = 1)
                Box(
                    Modifier
                        .fillMaxWidth(.7f)
                        .height(6.dp + 90.dp * (words.toFloat() / most))
                        .background(if (words == 0L) colors.empty else if (day == today) colors.accent else lerp(colors.tint, colors.accent, .25f), RoundedCornerShape(6.dp)),
                )
                Text(day.dayOfWeek.getDisplayName(TextStyle.NARROW, Locale.ENGLISH), color = if (day == today) colors.text else colors.soft, size = 12.sp, weight = FontWeight.Medium)
            }
        }
    }
}

/** The y, filled from the tail up. */
@Composable
fun Filling(part: Float, height: Int, modifier: Modifier) {
    val (empty, full) = colors.onTint.copy(alpha = .15f).toArgb() to colors.accent.toArgb()
    Canvas(modifier.size((height * Logo.WIDTH / Logo.HEIGHT).dp, height.dp)) {
        val scale = size.height / Logo.HEIGHT
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        val canvas = drawContext.canvas.nativeCanvas
        canvas.save()
        canvas.scale(scale, scale)
        paint.color = empty
        Logo.draw(canvas, paint)
        canvas.clipRect(0f, Logo.HEIGHT * (1 - part), Logo.WIDTH, Logo.HEIGHT)
        paint.color = full
        Logo.draw(canvas, paint)
        canvas.restore()
    }
}

fun duration(minutes: Double): String {
    val all = minutes.roundToInt()
    return if (all < 60) "$all min" else "${number(all / 60L)} h ${all % 60} min"
}

@Composable
private fun AllLevels(levels: List<Level>, current: Int, onClose: () -> Unit) {
    Popup("All levels", onClose, { Button("Done", primary = true, onClick = onClose) }) {
        Column(Modifier.verticalScroll(rememberScrollState())) {
            levels.forEachIndexed { i, level ->
                val color = if (i <= current) colors.text else colors.soft
                val weight = if (i == current) FontWeight.SemiBold else FontWeight.Normal
                Row(Modifier.padding(vertical = 7.dp)) {
                    Text("${i + 1}", Modifier.width(30.dp), color, 14.sp, weight)
                    Text(level.name, Modifier.weight(1f), color, 14.sp, weight)
                    Text(if (i == 0) "0" else "${number(level.from)} words", color = color, size = 14.sp, weight = weight)
                }
                Line()
            }
        }
    }
}

@Composable
private fun Share(name: String, words: Long, favorites: List<String>, onClose: () -> Unit) {
    val context = LocalContext.current
    var include by remember { mutableStateOf(favorites.isNotEmpty()) }
    val picture = remember(include) { card(name, words, if (include) favorites else emptyList()) }
    Popup(
        "Share your level",
        onClose,
        {
            Button("Cancel", onClick = onClose)
            Button("Share image", primary = true) {
                share(context, picture)
                onClose()
            }
        },
    ) {
        Image(
            picture.asImageBitmap(),
            "$name, ${number(words)} words, spoken",
            Modifier.fillMaxWidth().padding(vertical = 12.dp).clip(RoundedCornerShape(10.dp)),
            contentScale = ContentScale.FillWidth,
        )
        if (favorites.isNotEmpty()) Check(include, onChange = { include = it }) { Text("Include my most used words", size = 14.sp) }
    }
}

/** Three times as large as it shows, so that it stays sharp wherever it goes. */
private fun card(name: String, words: Long, favorites: List<String>): Bitmap {
    val picture = Bitmap.createBitmap(338 * 3, 125 * 3, Bitmap.Config.ARGB_8888)
    val canvas = android.graphics.Canvas(picture)
    val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xff2b1259.toInt() }
    canvas.drawColor(0xffcdb8ff.toInt())
    canvas.scale(3f, 3f)
    canvas.save()
    canvas.translate(20f, 20f)
    canvas.scale(85 / Logo.HEIGHT, 85 / Logo.HEIGHT)
    Logo.draw(canvas, paint)
    canvas.restore()

    fun write(text: String, top: Float, size: Float, bold: Boolean = false) {
        paint.typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL).takeIf { bold } ?: Typeface.DEFAULT
        paint.textSize = size
        // Long words get smaller instead of being cut off.
        paint.textSize = size * minOf(1f, (338 - 111 - 16) / paint.measureText(text))
        canvas.drawText(text, 111f, top, paint)
    }
    val top = if (favorites.isEmpty()) 60f else 48f
    write(name, top, 26f, bold = true)
    write("${number(words)} words, spoken", top + 22, 14f)
    if (favorites.isNotEmpty()) write("Says “${favorites.joinToString("”, “")}” a lot", top + 50, 14f)
    return picture
}

private fun share(context: Context, picture: Bitmap) {
    val file = File(context.cacheDir, "shared/yapadoo-level.png")
    file.parentFile?.mkdirs()
    file.outputStream().use { picture.compress(Bitmap.CompressFormat.PNG, 100, it) }
    val link = FileProvider.getUriForFile(context, "app.yapadoo.files", file)
    val send = Intent(Intent.ACTION_SEND).apply {
        type = "image/png"
        putExtra(Intent.EXTRA_STREAM, link)
        clipData = ClipData.newRawUri(null, link)
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    context.startActivity(Intent.createChooser(send, null))
}
