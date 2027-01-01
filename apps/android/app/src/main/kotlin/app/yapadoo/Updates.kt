package app.yapadoo

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.SharedPreferences
import android.content.pm.PackageInstaller
import android.content.pm.PackageInstaller.SessionParams
import android.os.Build
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.ContextCompat
import androidx.core.content.IntentCompat
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONException
import org.json.JSONObject
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.DigestInputStream
import java.security.MessageDigest

private const val INSTALLED = "app.yapadoo.INSTALLED"
private const val DAY = 24 * 60 * 60 * 1000L

private val STORES = setOf("com.android.vending", "org.fdroid.fdroid", "com.amazon.venezia", "com.sec.android.app.samsungapps")

class Found(val version: String, val code: Int, val url: String, val sha256: String, val bytes: Long)

/** When Yapadoo last looked for updates, and which one it told the user about. */
fun Context.updateNotes(): SharedPreferences = getSharedPreferences("updates", Context.MODE_PRIVATE)

/** Stores update their apps themselves. */
fun Context.updatesItself(): Boolean {
    if (BuildConfig.UPDATES.isEmpty()) return false
    @Suppress("DEPRECATION")
    val installer = if (Build.VERSION.SDK_INT >= 30) packageManager.getInstallSourceInfo(packageName).installingPackageName
    else packageManager.getInstallerPackageName(packageName)
    return installer !in STORES
}

private fun open(url: String) = (URL(url).openConnection() as HttpURLConnection).apply {
    connectTimeout = 20_000
    readTimeout = 30_000
}

/** Asks the internet, so not for the main thread. */
fun newerVersion(): Found? {
    val connection = open(BuildConfig.UPDATES)
    try {
        // The newest release may be one without an Android app.
        if (connection.responseCode == 404) return null
        if (connection.responseCode != 200) throw IOException()
        val news = JSONObject(connection.inputStream.bufferedReader().readText())
        if (news.getInt("code") <= BuildConfig.VERSION_CODE || news.getInt("android") > Build.VERSION.SDK_INT) return null
        return Found(news.getString("version"), news.getInt("code"), news.getString("url"), news.getString("sha256"), news.getLong("bytes"))
    } finally {
        connection.disconnect()
    }
}

/**
 * Looks for new versions and installs them. Android itself makes sure that an update has the same signature as the
 * installed app, so nobody else can slip one in.
 */
class Updates(private val app: MainActivity, private val scope: CoroutineScope) {
    private val times = app.updateNotes()
    private var found by mutableStateOf<Found?>(null)
    /** The new version, if there is one. */
    val version get() = found?.version
    var status by mutableStateOf<String?>(null)
        private set
    var busy by mutableStateOf(false)
        private set

    val possible = app.updatesItself()

    /** At most once a day, and quiet unless there is something new. */
    fun checkDaily() {
        val told = times.getInt("told", 0) > BuildConfig.VERSION_CODE
        val due = told && found == null || System.currentTimeMillis() - times.getLong("checked", 0) !in 0..DAY
        if (possible && due && app.settings.getBoolean("check_updates")) check(quiet = true)
    }

    fun check(quiet: Boolean = false) = work(quiet) {
        if (!quiet) status = "Checking…"
        found = withContext(Dispatchers.IO) { newerVersion() }
        times.edit().putLong("checked", System.currentTimeMillis()).apply()
        status = if (found == null && !quiet) "You have the newest version" else null
    }

    fun install() = work(quiet = false) {
        val update = found ?: return@work
        status = "Downloading…"
        withContext(Dispatchers.IO) { fetch(update) }
        status = "Installing. Yapadoo closes when it’s done."
    }

    private fun work(quiet: Boolean, block: suspend () -> Unit) {
        if (busy) return
        busy = true
        scope.launch {
            try {
                block()
            } catch (problem: Problem) {
                if (!quiet) status = problem.message
            } catch (_: IOException) {
                if (!quiet) status = "That didn’t work. Check your internet connection and try again."
            } catch (_: JSONException) {
                if (!quiet) status = "That didn’t work. Try again later."
            } finally {
                busy = false
            }
        }
    }

    /** Hands the APK to Android while it downloads, and has it installed if it arrived whole. */
    private fun fetch(update: Found) {
        val installer = app.packageManager.packageInstaller
        // Left over from a download that was interrupted.
        installer.mySessions.forEach { runCatching { installer.abandonSession(it.sessionId) } }
        val params = SessionParams(SessionParams.MODE_FULL_INSTALL).apply {
            setAppPackageName(app.packageName)
            setSize(update.bytes)
            if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val id = installer.createSession(params)
        val connection = open(update.url)
        try {
            if (connection.responseCode != 200) throw IOException()
            val hash = MessageDigest.getInstance("SHA-256")
            installer.openSession(id).use { session ->
                session.openWrite("yapadoo", 0, -1).use { to ->
                    DigestInputStream(connection.inputStream, hash).use { it.copyTo(to) }
                    session.fsync(to)
                }
                if (hash.digest().joinToString("") { "%02x".format(it) } != update.sha256) throw Problem("The download arrived damaged. Try again.")
                listen()
                val answer = Intent(INSTALLED).setPackage(app.packageName)
                // Android adds the result to it.
                val changeable = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(app, id, answer, PendingIntent.FLAG_UPDATE_CURRENT or changeable).intentSender)
            }
        } catch (error: Exception) {
            runCatching { installer.abandonSession(id) }
            throw error
        } finally {
            connection.disconnect()
        }
    }

    private fun listen() {
        val context = app.applicationContext
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, result: Intent) {
                when (result.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
                    PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                        val question = IntentCompat.getParcelableExtra(result, Intent.EXTRA_INTENT, Intent::class.java)
                        if (question != null) app.startActivity(question)
                        return
                    }
                    PackageInstaller.STATUS_SUCCESS -> status = null
                    PackageInstaller.STATUS_FAILURE_ABORTED -> status = "The update was canceled"
                    PackageInstaller.STATUS_FAILURE_STORAGE -> status = "There isn’t enough free space on your phone."
                    PackageInstaller.STATUS_FAILURE_CONFLICT, PackageInstaller.STATUS_FAILURE_INCOMPATIBLE ->
                        status = "This update doesn’t fit the Yapadoo you have. Install it from the website instead."
                    else -> status = "Android couldn’t install the update"
                }
                context.unregisterReceiver(this)
            }
        }
        ContextCompat.registerReceiver(context, receiver, IntentFilter(INSTALLED), ContextCompat.RECEIVER_NOT_EXPORTED)
    }
}
