package app.yapadoo

import android.annotation.SuppressLint
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaRecorder
import android.os.Process
import kotlin.math.log10

private const val RATE = 16_000
/** People tap while still finishing the last word. */
private const val TAIL = 200L
private const val LONGEST = 10 * 60_000L

/**
 * Listens on its own thread and passes what it hears to [Core]. Calls [onLevel] with the loudness about 20 times a
 * second, and [onEnd] once after [stop], with a problem if the microphone didn't work. Both on that thread.
 */
class Microphone(private val onLevel: (Float) -> Unit, private val onEnd: (Problem?) -> Unit) {
    @Volatile private var endAt = System.currentTimeMillis() + LONGEST
    @Volatile private var canceled = false

    init {
        Thread(::listen, "microphone").start()
    }

    fun stop() {
        endAt = System.currentTimeMillis() + TAIL
    }

    /** Stops without calling [onEnd]. */
    fun cancel() {
        canceled = true
    }

    private fun listen() {
        // Whatever isn't picked up in time is lost, so nothing may hold this up.
        Process.setThreadPriority(Process.THREAD_PRIORITY_URGENT_AUDIO)
        val problem = try {
            record()
        } catch (_: SecurityException) {
            Problem("Microphone is off for Yapadoo")
        }
        if (!canceled) onEnd(problem)
    }

    // Without the permission it throws, which is handled above.
    @SuppressLint("MissingPermission")
    private fun record(): Problem? {
        val mono = AudioFormat.CHANNEL_IN_MONO
        val float = AudioFormat.ENCODING_PCM_FLOAT
        // Room for a second, in case the phone is busy.
        val room = maxOf(AudioRecord.getMinBufferSize(RATE, mono, float), RATE * Float.SIZE_BYTES)
        val recorder = try {
            AudioRecord(MediaRecorder.AudioSource.VOICE_RECOGNITION, RATE, mono, float, room)
        } catch (_: IllegalArgumentException) {
            return Problem("The microphone didn’t start")
        }
        try {
            if (recorder.state != AudioRecord.STATE_INITIALIZED) throw SecurityException()
            recorder.startRecording()
            if (recorder.recordingState != AudioRecord.RECORDSTATE_RECORDING) return Problem("Another app is using the microphone")
            val samples = FloatArray(RATE / 20)
            while (!canceled && System.currentTimeMillis() < endAt) {
                val count = recorder.read(samples, 0, samples.size, AudioRecord.READ_BLOCKING)
                if (count < 0) return Problem("The microphone stopped working")
                Core.push(samples, count)
                onLevel(loudness(samples, count))
            }
            return null
        } catch (_: IllegalStateException) {
            return Problem("The microphone didn’t start")
        } finally {
            recorder.release()
        }
    }
}

/** 0 for a quiet room (-55 dB), 1 for loud speech (-15 dB). */
private fun loudness(samples: FloatArray, count: Int): Float {
    var power = 0f
    for (i in 0 until count) power += samples[i] * samples[i]
    return ((10 * log10(maxOf(power / maxOf(count, 1), 1e-10f)) + 55) / 40).coerceIn(0f, 1f)
}
