package app.yapadoo.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog

/** The logo's plum and lilac on quiet backgrounds. Dark is black, which saves power on most phones. */
class Colors(
    val page: Color,
    val group: Color,
    val text: Color,
    val soft: Color,
    val line: Color,
    val border: Color,
    val accent: Color,
    val onAccent: Color,
    /** Behind what should stand out a little. */
    val tint: Color,
    val onTint: Color,
    val danger: Color,
    val empty: Color,
)

val Light = Colors(
    page = Color(0xfff7f5fb),
    group = Color(0xffffffff),
    text = Color(0xff1b1524),
    soft = Color(0xff655f70),
    line = Color(0xffece8f3),
    border = Color(0xff8d8798),
    accent = Color(0xff2b1259),
    onAccent = Color(0xffffffff),
    tint = Color(0xffe6dbff),
    onTint = Color(0xff2b1259),
    danger = Color(0xffb3261e),
    empty = Color(0xffe3deec),
)

val Dark = Colors(
    page = Color(0xff000000),
    group = Color(0xff131117),
    text = Color(0xfff5f2fa),
    soft = Color(0xffa8a2b4),
    line = Color(0xff231f2a),
    border = Color(0xff77717f),
    accent = Color(0xffcdb8ff),
    onAccent = Color(0xff2b1259),
    tint = Color(0xff241a3d),
    onTint = Color(0xffdccdff),
    danger = Color(0xffff8a80),
    empty = Color(0xff2b2633),
)

val LocalColors = staticCompositionLocalOf { Light }
val colors @Composable get() = LocalColors.current

private val Rounded = CircleShape
val Card = RoundedCornerShape(20.dp)

@Composable
fun Text(
    text: String,
    modifier: Modifier = Modifier,
    color: Color = colors.text,
    size: TextUnit = 16.sp,
    weight: FontWeight = FontWeight.Normal,
    align: TextAlign = TextAlign.Start,
    lines: Int = Int.MAX_VALUE,
) = BasicText(
    text,
    modifier,
    // Large letters need less room around them.
    if (size.value >= 22) TextStyle(color = color, fontSize = size, lineHeight = size * 1.2, letterSpacing = (-.02).em, fontWeight = weight, textAlign = align)
    else TextStyle(color = color, fontSize = size, lineHeight = size * 1.4, fontWeight = weight, textAlign = align),
    maxLines = lines,
    overflow = TextOverflow.Ellipsis,
)

@Composable
fun Soft(text: String, modifier: Modifier = Modifier, align: TextAlign = TextAlign.Start, lines: Int = Int.MAX_VALUE) =
    Text(text, modifier, colors.soft, 14.sp, align = align, lines = lines)

@Composable
fun Title(text: String, modifier: Modifier = Modifier) =
    Text(text, modifier.semantics { heading() }, size = 30.sp, weight = FontWeight.SemiBold)

@Composable
fun Heading(text: String, modifier: Modifier = Modifier) =
    Text(text, modifier.padding(start = 4.dp, top = 28.dp, bottom = 10.dp).semantics { heading() }, colors.soft, 14.sp, weight = FontWeight.SemiBold)

@Composable
fun Button(
    text: String,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    primary: Boolean = false,
    danger: Boolean = false,
    large: Boolean = false,
    onClick: () -> Unit,
) {
    val color = if (primary) colors.onAccent else if (danger) colors.danger else colors.text
    Box(
        modifier
            .alpha(if (enabled) 1f else .35f)
            .defaultMinSize(minHeight = if (large) 56.dp else 48.dp)
            .padding(vertical = if (large) 0.dp else 3.dp)
            .clip(Rounded)
            .background(if (primary) colors.accent else colors.empty)
            .clickable(enabled, role = Role.Button, onClick = onClick)
            .padding(horizontal = if (large) 24.dp else 16.dp, vertical = if (large) 16.dp else 10.dp),
        Alignment.Center,
    ) {
        Text(text, color = color, size = if (large) 17.sp else 14.sp, weight = FontWeight.Medium, align = TextAlign.Center)
    }
}

/** A round button with only a picture. */
@Composable
fun Small(icon: Icon, label: String, modifier: Modifier = Modifier, color: Color = colors.text, size: Dp = 24.dp, onClick: () -> Unit) {
    Box(
        modifier.size(48.dp).clip(CircleShape).clickable(role = Role.Button, onClick = onClick).semantics { contentDescription = label },
        Alignment.Center,
    ) { Picture(icon, color = color, size = size) }
}

/** The top of a screen that was opened from another one. */
@Composable
fun Top(title: String, onBack: () -> Unit) {
    Row(Modifier.fillMaxWidth().padding(start = 4.dp, end = 20.dp, top = 8.dp, bottom = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Small(Icon.Back, "Back", onClick = onBack)
        Text(title, Modifier.padding(start = 4.dp).semantics { heading() }, size = 20.sp, weight = FontWeight.SemiBold)
    }
}

/** A button without a border, for what matters less. */
@Composable
fun Plain(text: String, label: String = text, strong: Boolean = false, onClick: () -> Unit) {
    Box(
        Modifier.defaultMinSize(48.dp, 48.dp).clip(Rounded).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 6.dp),
        Alignment.Center,
    ) {
        Text(
            text,
            Modifier.semantics { contentDescription = label },
            if (strong) colors.accent else colors.soft,
            14.sp,
            FontWeight.Medium,
        )
    }
}

@Composable
fun Group(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Column(modifier.fillMaxWidth().clip(Card).background(colors.group), content = content)
}

@Composable
fun Line() = Spacer(Modifier.fillMaxWidth().padding(horizontal = 18.dp).height(1.dp).background(colors.line))

@Composable
fun Entry(name: String, why: String? = null, modifier: Modifier = Modifier, icon: Icon? = null, end: @Composable RowScope.() -> Unit = {}) {
    Row(
        modifier.fillMaxWidth().heightIn(min = 60.dp).padding(horizontal = 18.dp, vertical = 8.dp),
        Arrangement.spacedBy(16.dp),
        Alignment.CenterVertically,
    ) {
        if (icon != null) Picture(icon, color = colors.soft, size = 22.dp)
        Column(Modifier.weight(1f)) {
            Text(name)
            if (why != null) Soft(why)
        }
        end()
    }
}

/** A row that opens something. */
@Composable
fun Open(name: String, value: String? = null, icon: Icon? = null, onClick: () -> Unit) =
    Entry(name, modifier = Modifier.clickable(role = Role.Button, onClick = onClick), icon = icon) {
        if (value != null) Soft(value, lines = 1)
        Picture(Icon.Next, color = colors.soft, size = 18.dp)
    }

/** A few choices next to each other, one of them chosen. */
@Composable
fun <T> Choices(all: List<Pair<T, String>>, chosen: T, modifier: Modifier = Modifier, onChoose: (T) -> Unit) {
    Row(modifier.fillMaxWidth().clip(CircleShape).background(colors.empty).padding(4.dp).selectableGroup()) {
        for ((value, name) in all) {
            val on = value == chosen
            Box(
                Modifier
                    .weight(1f)
                    .heightIn(min = 40.dp)
                    .clip(CircleShape)
                    .then(if (on) Modifier.background(colors.accent) else Modifier)
                    .selectable(on, role = Role.RadioButton) { onChoose(value) },
                Alignment.Center,
            ) { Text(name, color = if (on) colors.onAccent else colors.text, size = 14.sp, weight = FontWeight.Medium) }
        }
    }
}

/** A row that switches something. All of it can be tapped. */
@Composable
fun Switch(name: String, why: String? = null, on: Boolean, enabled: Boolean = true, icon: Icon? = null, onChange: (Boolean) -> Unit) {
    Entry(name, why, Modifier.toggleable(on, enabled, Role.Switch, onValueChange = onChange), icon) {
        Box(
            Modifier
                .alpha(if (enabled) 1f else .4f)
                .size(46.dp, 28.dp)
                .background(if (on) colors.accent else colors.border, CircleShape)
                .padding(3.dp),
            if (on) Alignment.CenterEnd else Alignment.CenterStart,
        ) {
            Box(Modifier.size(22.dp).background(if (on) colors.onAccent else Color.White, CircleShape))
        }
    }
}

@Composable
fun Check(on: Boolean, modifier: Modifier = Modifier, onChange: (Boolean) -> Unit, content: @Composable RowScope.() -> Unit) {
    Row(
        modifier.fillMaxWidth().heightIn(min = 48.dp).toggleable(on, role = Role.Checkbox, onValueChange = onChange),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        val (accent, tick) = colors.accent to colors.onAccent
        val shape = RoundedCornerShape(7.dp)
        Canvas(
            Modifier
                .size(24.dp)
                .background(if (on) accent else Color.Transparent, shape)
                .border(1.dp, if (on) accent else colors.border, shape),
        ) {
            if (!on) return@Canvas
            val unit = size.width / 14
            val corner = androidx.compose.ui.geometry.Offset(6 * unit, 10.5f * unit)
            drawLine(tick, androidx.compose.ui.geometry.Offset(3 * unit, 7.5f * unit), corner, 1.6f * unit, StrokeCap.Round)
            drawLine(tick, corner, androidx.compose.ui.geometry.Offset(11.5f * unit, 4 * unit), 1.6f * unit, StrokeCap.Round)
        }
        content()
    }
}

@Composable
fun Field(
    value: String,
    hint: String,
    modifier: Modifier = Modifier,
    lines: Int = 1,
    /** Whether the keyboard opens right away. */
    focus: Boolean = false,
    onDone: (() -> Unit)? = null,
    onChange: (String) -> Unit,
) {
    val requester = remember { FocusRequester() }
    if (focus) LaunchedEffect(Unit) { requester.requestFocus() }
    BasicTextField(
        value,
        onChange,
        modifier.fillMaxWidth().focusRequester(requester).semantics { contentDescription = hint },
        textStyle = TextStyle(color = colors.text, fontSize = 16.sp, lineHeight = 22.sp),
        cursorBrush = SolidColor(colors.accent),
        singleLine = lines == 1,
        minLines = lines,
        keyboardOptions = if (onDone != null) KeyboardOptions(imeAction = ImeAction.Done) else KeyboardOptions.Default,
        keyboardActions = KeyboardActions(onDone = { onDone?.invoke() }),
        decorationBox = { field ->
            val shape = RoundedCornerShape(if (lines == 1) 26.dp else 20.dp)
            Box(Modifier.background(colors.group, shape).border(1.dp, colors.empty, shape).padding(horizontal = 18.dp, vertical = 14.dp)) {
                if (value.isEmpty()) Text(hint, color = colors.soft, size = 16.sp)
                field()
            }
        },
    )
}

@Composable
fun Popup(title: String, onClose: () -> Unit, buttons: @Composable RowScope.() -> Unit, content: @Composable ColumnScope.() -> Unit) {
    Dialog(onClose) {
        Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(28.dp)).background(colors.page).padding(24.dp)) {
            Text(title, Modifier.padding(bottom = 8.dp).semantics { heading() }, size = 20.sp, weight = FontWeight.SemiBold)
            Column(Modifier.weight(1f, fill = false), content = content)
            Row(Modifier.fillMaxWidth().padding(top = 16.dp), Arrangement.spacedBy(8.dp, Alignment.End), content = buttons)
        }
    }
}

@Composable
fun Gap(height: Int) = Spacer(Modifier.height(height.dp))

@Composable
fun Space(width: Int) = Spacer(Modifier.width(width.dp))
