package app.yapadoo.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/** Lines on a 24 x 24 grid. */
enum class Icon(val path: String) {
    Home("M4 11L12 4.5L20 11V18.5A1.5 1.5 0 0 1 18.5 20H5.5A1.5 1.5 0 0 1 4 18.5ZM9.5 20V14H14.5V20"),
    Words("M5 5.5A1.5 1.5 0 0 1 6.5 4H19V20H6.5A1.5 1.5 0 0 1 5 18.5ZM5 17.5A1.5 1.5 0 0 1 6.5 16H19M9 8H15"),
    Chart("M5 20V13M12 20V4M19 20V9"),
    Settings("M4 7H13M17.5 7H20M4 17H6.5M11 17H20M13 7A2.25 2.25 0 1 0 17.5 7A2.25 2.25 0 1 0 13 7M6.5 17A2.25 2.25 0 1 0 11 17A2.25 2.25 0 1 0 6.5 17"),
    Search("M4.5 10.5A6 6 0 1 0 16.5 10.5A6 6 0 1 0 4.5 10.5M15 15L20 20"),
    Back("M10.5 5.5L4 12L10.5 18.5M4 12H20"),
    Next("M9.5 6L15.5 12L9.5 18"),
    Close("M6 6L18 18M18 6L6 18"),
    Tick("M5 12.5L10 17.5L19 7"),
    More("M12 5.5V5.51M12 12V12.01M12 18.5V18.51"),
    Plus("M12 5V19M5 12H19"),
    Microphone("M9 6.5A3 3 0 0 1 15 6.5V11.5A3 3 0 0 1 9 11.5ZM5.5 11.5A6.5 6.5 0 0 0 18.5 11.5M12 18V21"),
    Text("M5 7V5H19V7M12 5V19M9 19H15"),
    Language("M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12M3.5 12H20.5M12 3.5C8 8 8 16 12 20.5C16 16 16 8 12 3.5"),
    Button("M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12M9 12A3 3 0 1 0 15 12A3 3 0 1 0 9 12"),
    History("M4 12A8 8 0 1 0 6.5 6.2L4 8.5M4 4V8.5H8.5M12 8V12.5L15 14"),
    Look("M20 14A8.5 8.5 0 1 1 10 4A7 7 0 0 0 20 14Z"),
    Styles("M4 18L8.5 6L13 18M5.5 14H11.5M15 15.5A2.5 2.5 0 1 0 20 15.5A2.5 2.5 0 1 0 15 15.5M20 12.5V18"),
    Tidy("M11 4L12.8 9.2L18 11L12.8 12.8L11 18L9.2 12.8L4 11L9.2 9.2ZM18.5 15.5V20.5M16 18H21"),
    Levels("M12 4L14.4 9.3L20 9.9L15.8 13.7L17 19.3L12 16.4L7 19.3L8.2 13.7L4 9.9L9.6 9.3Z"),
    About("M3.5 12A8.5 8.5 0 1 0 20.5 12A8.5 8.5 0 1 0 3.5 12M12 11V16.5M12 7.75V7.76"),
}

@Composable
fun Picture(icon: Icon, modifier: Modifier = Modifier, color: Color = colors.text, size: Dp = 24.dp) {
    val path = remember(icon) { PathParser().parsePathString(icon.path).toPath() }
    Canvas(modifier.size(size)) {
        scale(this.size.width / 24, androidx.compose.ui.geometry.Offset.Zero) {
            drawPath(path, color, style = Stroke(if (icon == Icon.More) 2.6f else 1.8f, cap = StrokeCap.Round, join = StrokeJoin.Round))
        }
    }
}
