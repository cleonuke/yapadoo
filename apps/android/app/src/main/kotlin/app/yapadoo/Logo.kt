package app.yapadoo

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path

/** The smiling y from `docs/design/logo`, which is [WIDTH] x [HEIGHT] there. */
object Logo {
    const val WIDTH = 344f
    const val HEIGHT = 400f
    private const val EYES = 50f
    private const val MOUTH = 130f

    private val mouth = Path().apply {
        moveTo(10f, 130f)
        rLineTo(84f, 0f)
        arcTo(94f, 52f, 250f, 208f, 180f, -180f, false)
        rLineTo(84f, 0f)
        rLineTo(0f, 100f)
        arcTo(10f, 68f, 334f, 392f, 0f, 90f, false)
        rLineTo(0f, -100f)
        arcTo(10f, -32f, 334f, 292f, 90f, 90f, false)
        close()
    }

    /** [open] stretches the mouth from its top, and [eyes] goes from 1 to 0 as they close. */
    fun draw(canvas: Canvas, paint: Paint, open: Float = 1f, eyes: Float = 1f) {
        val tall = 42f * eyes.coerceAtLeast(.18f)
        canvas.drawOval(10f, EYES - tall, 94f, EYES + tall, paint)
        canvas.drawOval(250f, EYES - tall, 334f, EYES + tall, paint)
        canvas.save()
        canvas.scale(1f, open, WIDTH / 2, MOUTH)
        canvas.drawPath(mouth, paint)
        canvas.restore()
    }
}
