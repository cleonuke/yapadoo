package app.yapadoo

import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.drawable.GradientDrawable
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewConfiguration
import android.view.WindowManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.animation.DecelerateInterpolator
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import kotlin.math.hypot
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.roundToInt
import kotlin.math.sin

private const val BLACK = 0xff000000.toInt()
private const val BORDER = 0xff37323f.toInt()
private const val RAISED = 0xff2a2631.toInt()
private const val TEXT = 0xfff5f2fa.toInt()
private const val LILAC = 0xffcdb8ff.toInt()
private const val PLUM = 0xff2b1259.toInt()

/** How long a finger has to rest on the button to talk while holding it. */
private const val HOLD = 250L
/** How far the finger can stray while talking, in dp. */
private const val AWAY = 64
/** When an unused button gets smaller. */
private const val UNUSED = 5_000L
private const val MARGIN = 8
/** 30 pictures a second are enough for these, and leave the phone more time for the words. */
private const val FRAME = 33L

typealias Action = Pair<String, () -> Unit>

/** What the user can do with the button. */
interface BarActions {
    fun tap()
    /** The finger rests on the button. Returns whether that started listening. */
    fun hold(): Boolean
    fun release()
    fun cancel()
    /** Dragged onto the target at the bottom. */
    fun hide()
}

/**
 * The floating button with the y, and the messages next to it. Plain views, which are lighter than Compose.
 *
 * It sits at the left or right edge of the screen. Whatever it says or offers grows from there towards the middle, so
 * the button itself never moves from under the finger.
 */
class Bar(private val context: Context, private val place: ButtonPlace, private val actions: BarActions) {
    private val windows = context.getSystemService(WindowManager::class.java)
    private val density = context.resources.displayMetrics.density
    private val main = Handler(Looper.getMainLooper())

    private val message = LinearLayout(context).apply {
        gravity = Gravity.CENTER_VERTICAL
        background = pill()
        minimumHeight = 48.dp
        visibility = View.GONE
    }
    private val button = TalkButton(context)
    private val waves = Waves(context).apply { visibility = View.GONE }
    private val cancel = CancelButton(context).apply {
        visibility = View.GONE
        contentDescription = "Cancel"
        setOnClickListener { actions.cancel() }
    }
    private val capsule = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL }
    private val row = LinearLayout(context).apply { gravity = Gravity.CENTER_VERTICAL }
    private val window = overlay(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE)
    private val target = HideTarget(context)

    private var shown = false
    private var keyboardTop = 0
    /** Distance of the button from the edge it belongs to. */
    private var aside = MARGIN.dp
    private var above = place.above.takeIf { it >= 0 } ?: 72.dp
    private var moving: ValueAnimator? = null

    var hasNotice = false
        private set

    init {
        button.setOnClickListener { actions.tap() }
        button.setOnTouchListener(Touch())
        arrange()
        idle()
    }

    private val Int.dp get() = (this * density).roundToInt()

    private fun overlay(flags: Int) = WindowManager.LayoutParams(
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.WRAP_CONTENT,
        WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
        flags or WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
        PixelFormat.TRANSLUCENT,
    ).apply { title = "Yapadoo" }

    fun show(keyboardTop: Int) {
        if (shown && keyboardTop == this.keyboardTop) return
        this.keyboardTop = keyboardTop
        position()
        if (shown) return
        windows.addView(row, window)
        shown = true
        row.alpha = 0f
        button.scaleX = .6f
        button.scaleY = .6f
        row.animate().alpha(1f).setDuration(120)
        button.animate().scaleX(1f).scaleY(1f).setDuration(160).setInterpolator(DecelerateInterpolator())
        used()
    }

    fun hide() {
        if (!shown) return
        shown = false
        moving?.cancel()
        main.removeCallbacks(shrink)
        row.animate().cancel()
        button.animate().cancel()
        windows.removeView(row)
    }

    /** After the user changed how it should look. */
    fun restyle() {
        above = place.above.takeIf { it >= 0 } ?: 72.dp
        arrange()
        used()
        position()
    }

    /** The button at the edge, and everything else on its inner side. */
    private fun arrange() {
        val left = place.onLeft
        button.size = place.size
        val wide = LinearLayout.LayoutParams.WRAP_CONTENT
        capsule.removeAllViews()
        listOf(cancel, waves, button).let { if (left) it.reversed() else it }.forEach(capsule::addView)
        row.removeAllViews()
        val beside = LinearLayout.LayoutParams(wide, wide).apply { if (left) leftMargin = 8.dp else rightMargin = 8.dp }
        if (left) row.addView(capsule)
        row.addView(message, beside)
        if (!left) row.addView(capsule)
    }

    @SuppressLint("RtlHardcoded") // Left and right are the edges of the screen here, whatever the language.
    private fun position() {
        window.gravity = Gravity.TOP or if (place.onLeft) Gravity.LEFT else Gravity.RIGHT
        window.x = aside
        window.y = keyboardTop - above - maxOf(button.size, 48).dp
        if (shown) windows.updateViewLayout(row, window)
    }

    /** Back to the nearest edge. */
    private fun snap() {
        val width = context.resources.displayMetrics.widthPixels
        if (aside + button.size.dp / 2 > width / 2) {
            aside = width - aside - button.size.dp
            place.onLeft = !place.onLeft
            arrange()
        }
        above = above.coerceIn(0, maxOf(0, keyboardTop - (button.size + 48).dp))
        place.above = above
        moving?.cancel()
        moving = ValueAnimator.ofInt(aside, MARGIN.dp).apply {
            duration = 180
            interpolator = DecelerateInterpolator()
            addUpdateListener {
                aside = it.animatedValue as Int
                position()
            }
            start()
        }
    }

    private val shrink = Runnable { if (button.state == TalkButton.State.IDLE && !hasNotice) button.small = true }

    private fun used() {
        button.small = false
        main.removeCallbacks(shrink)
        if (place.shrinks) main.postDelayed(shrink, UNUSED)
    }

    fun idle() {
        set(TalkButton.State.IDLE, "Talk")
    }

    /** [holding] leaves out the buttons, because letting go is what finishes. */
    fun listening(holding: Boolean) {
        set(if (holding) TalkButton.State.HOLDING else TalkButton.State.LISTENING, "Finish and type")
    }

    fun finishing() {
        set(TalkButton.State.FINISHING, "Typing")
    }

    fun notice(text: String, choices: List<Action>) {
        set(TalkButton.State.IDLE, "Talk", text, choices)
        hasNotice = true
    }

    private fun set(state: TalkButton.State, label: String, text: String = "", choices: List<Action> = emptyList()) {
        hasNotice = false
        val listening = state == TalkButton.State.LISTENING || state == TalkButton.State.HOLDING
        button.state = state
        button.contentDescription = label
        capsule.background = if (listening) pill() else null
        waves.visibility = if (listening) View.VISIBLE else View.GONE
        cancel.visibility = if (state == TalkButton.State.LISTENING) View.VISIBLE else View.GONE
        val end = if (state == TalkButton.State.HOLDING) 10.dp else 0
        capsule.setPadding(if (place.onLeft) 0 else end, 0, if (place.onLeft) end else 0, 0)
        waves.level = 0f
        message.removeAllViews()
        if (text.isNotEmpty()) {
            message.addView(
                TextView(context).apply {
                    this.text = text
                    textSize = 14f
                    maxWidth = 220.dp
                    setTextColor(TEXT)
                    setPadding(16.dp, 8.dp, if (choices.isEmpty()) 16.dp else 4.dp, 8.dp)
                    accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
                },
            )
        }
        for ((name, action) in choices) message.addView(choice(name, action), LinearLayout.LayoutParams.WRAP_CONTENT, 48.dp)
        message.visibility = if (message.childCount == 0) View.GONE else View.VISIBLE
        used()
    }

    private fun choice(name: String, action: () -> Unit) = Button(context, null, android.R.attr.borderlessButtonStyle).apply {
        text = name
        isAllCaps = false
        textSize = 14f
        typeface = android.graphics.Typeface.create("sans-serif-medium", android.graphics.Typeface.NORMAL)
        setTextColor(LILAC)
        minWidth = 48.dp
        minimumWidth = 48.dp
        setPadding(14.dp, 0, 14.dp, 0)
        // Otherwise Bangla sits higher than the English next to it.
        if (Build.VERSION.SDK_INT >= 28) isFallbackLineSpacing = false
        setOnClickListener { action() }
    }

    fun level(level: Float) {
        waves.level = level
    }

    fun buzz(kind: Int) {
        button.performHapticFeedback(kind)
    }

    private fun pill() = GradientDrawable().apply {
        setColor(BLACK)
        setStroke(1.dp, BORDER)
        cornerRadius = 100 * density
    }

    /** Tap, hold to talk, or drag. */
    private inner class Touch : View.OnTouchListener {
        private val slop = ViewConfiguration.get(context).scaledTouchSlop
        private var from = floatArrayOf(0f, 0f)
        private var start = intArrayOf(0, 0)
        private var dragging = false
        private var holding = false

        private val hold = Runnable {
            // Before the answer, because listening already changes what the button shows.
            if (button.state == TalkButton.State.IDLE) holding = actions.hold()
        }

        @SuppressLint("ClickableViewAccessibility") // Taps still go to the click listener.
        override fun onTouch(view: View, event: MotionEvent): Boolean {
            val (x, y) = floatArrayOf(event.rawX - from[0], event.rawY - from[1])
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    moving?.cancel()
                    from = floatArrayOf(event.rawX, event.rawY)
                    start = intArrayOf(aside, above)
                    dragging = false
                    holding = false
                    used()
                    main.postDelayed(hold, HOLD)
                }
                MotionEvent.ACTION_MOVE -> {
                    if (holding) {
                        if (hypot(x, y) < AWAY.dp) return true
                        // They meant to move it, and only took their time.
                        holding = false
                        dragging = true
                        view.isPressed = false
                        actions.cancel()
                        idle()
                        target.show()
                    }
                    if (!dragging && maxOf(abs(x), abs(y)) > slop) {
                        dragging = true
                        main.removeCallbacks(hold)
                        view.isPressed = false
                        if (button.state == TalkButton.State.IDLE) target.show()
                    }
                    if (dragging) {
                        follow(x, y, event)
                        return true
                    }
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    main.removeCallbacks(hold)
                    if (holding) {
                        holding = false
                        view.isPressed = false
                        actions.release()
                        return true
                    }
                    if (dragging) {
                        // After a quick flick, this is the first to say where the finger got to.
                        if (event.actionMasked == MotionEvent.ACTION_UP) follow(x, y, event)
                        val away = target.hide() && event.actionMasked == MotionEvent.ACTION_UP
                        if (away) {
                            aside = MARGIN.dp
                            above = start[1]
                            actions.hide()
                        } else {
                            snap()
                        }
                        return true
                    }
                }
            }
            return false
        }

        private fun follow(x: Float, y: Float, event: MotionEvent) {
            aside = start[0] + (if (place.onLeft) x else -x).roundToInt()
            above = start[1] - y.roundToInt()
            position()
            target.near(event.rawX, event.rawY)
        }
    }

    /** Where to drop the button to be rid of it for a while. */
    private inner class HideTarget(context: Context) : LinearLayout(context) {
        private val place = overlay(WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE).apply {
            gravity = Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL
            y = 56.dp
            title = "Yapadoo hide"
        }
        private var over = false
        private val cross = CancelButton(context)

        init {
            gravity = Gravity.CENTER_VERTICAL
            background = pill()
            setPadding(4.dp, 4.dp, 20.dp, 4.dp)
            addView(cross)
            addView(
                TextView(context).apply {
                    text = "Hide for ${ButtonPlace.HIDE_MINUTES} minutes"
                    textSize = 15f
                    setTextColor(TEXT)
                },
            )
        }

        fun show() {
            over = false
            scaleX = 1f
            scaleY = 1f
            cross.strong = false
            if (!isAttachedToWindow) windows.addView(this, place)
        }

        fun near(x: Float, y: Float) {
            if (!isAttachedToWindow || width == 0) return
            val at = IntArray(2).also(::getLocationOnScreen)
            val now = hypot(maxOf(0f, abs(x - at[0] - width / 2) - width / 2), y - at[1] - height / 2) < 64.dp
            if (now == over) return
            over = now
            cross.strong = now
            animate().scaleX(if (now) 1.08f else 1f).scaleY(if (now) 1.08f else 1f).setDuration(100)
            if (now) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY)
        }

        /** Returns whether the button was dropped on it. */
        fun hide(): Boolean {
            if (isAttachedToWindow) windows.removeView(this)
            return over.also { over = false }
        }
    }
}

/** The y on its lilac circle. It turns into a tick while listening, and closes its eyes while it works out the words. */
@SuppressLint("ViewConstructor")
private class TalkButton(context: Context) : View(context) {
    enum class State { IDLE, LISTENING, HOLDING, FINISHING }

    private val density = resources.displayMetrics.density
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val line = tickPaint(PLUM, density)

    /** In dp. */
    var size = 48
        set(value) {
            field = value
            requestLayout()
        }
    var state = State.IDLE
        set(value) {
            field = value
            invalidate()
        }
    var small = false
        set(value) {
            if (field == value) return
            field = value
            animate().scaleX(if (value) .6f else 1f).scaleY(if (value) .6f else 1f).alpha(if (value) .7f else 1f).setDuration(160)
        }

    init {
        isClickable = true
        isFocusable = true
    }

    override fun onMeasure(width: Int, height: Int) {
        // Never smaller than a finger.
        val side = (maxOf(size, 48) * density).roundToInt()
        setMeasuredDimension(side, side)
    }

    override fun onDraw(canvas: Canvas) {
        val (x, y) = floatArrayOf(width / 2f, height / 2f)
        val radius = size * density / 2 - if (state == State.LISTENING || state == State.HOLDING) 5 * density else 0f
        fill.color = LILAC
        canvas.drawCircle(x, y, radius, fill)
        if (state == State.LISTENING) {
            val unit = radius / 12
            line.strokeWidth = 2.4f * unit
            canvas.drawLine(x - 4.8f * unit, y + .3f * unit, x - 1.4f * unit, y + 3.7f * unit, line)
            canvas.drawLine(x - 1.4f * unit, y + 3.7f * unit, x + 5f * unit, y - 3.4f * unit, line)
            return
        }
        var bounce = 0f
        if (state == State.FINISHING && ValueAnimator.areAnimatorsEnabled()) {
            bounce = sin(SystemClock.uptimeMillis() % 700 / 700f * 2 * PI).toFloat()
            postInvalidateDelayed(FRAME)
        }
        fill.color = PLUM
        val scale = radius * 1.12f / Logo.HEIGHT
        canvas.translate(x - Logo.WIDTH * scale / 2, y - Logo.HEIGHT * scale / 2 + bounce * 1.5f * density)
        canvas.scale(scale, scale)
        Logo.draw(canvas, fill, eyes = if (state == State.FINISHING) 0f else 1f)
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = Button::class.java.name
    }
}

private fun tickPaint(color: Int, density: Float) = Paint(Paint.ANTI_ALIAS_FLAG).apply {
    style = Paint.Style.STROKE
    strokeCap = Paint.Cap.ROUND
    strokeWidth = 2 * density
    this.color = color
}

@SuppressLint("ViewConstructor")
private class CancelButton(context: Context) : View(context) {
    private val density = resources.displayMetrics.density
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val line = tickPaint(TEXT, density)
    var strong = false
        set(value) {
            field = value
            invalidate()
        }

    init {
        isFocusable = true
    }

    override fun onMeasure(width: Int, height: Int) = setMeasuredDimension((48 * density).roundToInt(), (48 * density).roundToInt())

    override fun onDraw(canvas: Canvas) {
        val (x, y) = floatArrayOf(width / 2f, height / 2f)
        fill.color = if (strong) LILAC else RAISED
        line.color = if (strong) PLUM else TEXT
        canvas.drawCircle(x, y, 17 * density, fill)
        val arm = 5 * density
        canvas.drawLine(x - arm, y - arm, x + arm, y + arm, line)
        canvas.drawLine(x - arm, y + arm, x + arm, y - arm, line)
    }

    override fun onInitializeAccessibilityNodeInfo(info: AccessibilityNodeInfo) {
        super.onInitializeAccessibilityNodeInfo(info)
        info.className = Button::class.java.name
    }
}

/** Bars that move with the voice, so that people see they are heard. */
@SuppressLint("ViewConstructor")
private class Waves(context: Context) : View(context) {
    private val density = resources.displayMetrics.density
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = LILAC }
    private var calm = 0f

    /** From 0 to 1. */
    var level = 0f
        set(value) {
            field = value
            if (!ValueAnimator.areAnimatorsEnabled()) invalidate()
        }

    override fun onMeasure(width: Int, height: Int) = setMeasuredDimension((76 * density).roundToInt(), (48 * density).roundToInt())

    override fun onDraw(canvas: Canvas) {
        val moves = ValueAnimator.areAnimatorsEnabled()
        // Rises fast and falls slowly, like a voice.
        calm += (level - calm) * if (level > calm) .6f else .22f
        val time = if (moves) SystemClock.uptimeMillis() / 1000f else 0f
        val (wide, step) = floatArrayOf(3 * density, 6.5f * density)
        val left = (width - (BARS - 1) * step) / 2
        for (i in 0 until BARS) {
            // The ones in the middle move most.
            val reach = 1 - abs(i - (BARS - 1) / 2f) / BARS * 1.3f
            val sway = .6f + .4f * sin(time * (7 + i % 3 * 2) + i * 1.7f)
            val tall = wide + calm * reach * (if (moves) sway else .8f) * 26 * density
            val x = left + i * step
            canvas.drawRoundRect(x - wide / 2, (height - tall) / 2, x + wide / 2, (height + tall) / 2, wide / 2, wide / 2, paint)
        }
        if (moves) postInvalidateDelayed(FRAME)
    }

    private companion object {
        const val BARS = 10
    }
}
