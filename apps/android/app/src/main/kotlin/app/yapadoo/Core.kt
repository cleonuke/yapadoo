package app.yapadoo

import android.app.Application
import org.json.JSONArray
import org.json.JSONObject
import org.json.JSONTokener

class YapadooApp : Application() {
    override fun onCreate() {
        super.onCreate()
        Core.ask("open", JSONObject().put("folder", filesDir.path))
        UpdateJob.schedule(this)
    }
}

/** What went wrong, in words for the user. */
class Problem(message: String) : Exception(message)

/** The Rust side: `crates/yapadoo-android`. Everything Yapadoo knows and remembers is there. */
object Core {
    init {
        System.loadLibrary("yapadoo_android")
    }

    @JvmStatic
    private external fun call(method: String, arguments: String): String

    /** The next piece of audio, mono at 16 kHz. Returns right away. */
    @JvmStatic
    external fun push(samples: FloatArray, length: Int)

    /** Returns what JSON holds: an object, a list, text, a number, or null. Throws a [Problem]. */
    fun ask(method: String, arguments: Any? = null): Any? {
        val json = when (arguments) {
            null -> "null"
            is String -> JSONObject.quote(arguments)
            is List<*> -> JSONArray(arguments).toString()
            else -> arguments.toString()
        }
        val answer = JSONTokener(call(method, json)).nextValue() as JSONObject
        if (answer.has("error")) throw Problem(answer.getString("error"))
        return answer.opt("ok").takeIf { it != JSONObject.NULL }
    }

    fun askObject(method: String, arguments: Any? = null) = ask(method, arguments) as JSONObject
    fun askList(method: String, arguments: Any? = null) = ask(method, arguments) as JSONArray

    fun change(name: String, value: Any?) {
        ask("change", JSONObject().put(name, value ?: JSONObject.NULL))
    }
}

/** The text under this name, or null if there is none. */
fun JSONObject.text(name: String): String? = if (isNull(name)) null else getString(name)

fun JSONArray.objects(): List<JSONObject> = List(length()) { getJSONObject(it) }
fun JSONArray.strings(): List<String> = List(length()) { getString(it) }
