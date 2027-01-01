package app.yapadoo

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import app.yapadoo.ui.Dark
import app.yapadoo.ui.Light
import app.yapadoo.ui.LocalColors
import app.yapadoo.ui.Main
import app.yapadoo.ui.Setup
import org.json.JSONObject

class MainActivity : ComponentActivity() {
    /** What [Core] says, and what the phone allows. Read again whenever the user comes back. */
    var state by mutableStateOf(JSONObject())
        private set
    var hearing by mutableStateOf(false)
        private set
    var typing by mutableStateOf(false)
        private set
    /** Goes up when the user comes back, so that the screens show what was dictated meanwhile. */
    var visits by mutableStateOf(0)
        private set

    /** Goes up when the user taps the notification about a new version. */
    var updateTaps by mutableStateOf(0)
        private set

    val settings: JSONObject get() = state.getJSONObject("settings")

    private val ask = registerForActivityResult(RequestPermission()) { granted ->
        // Android only asks twice. After that, its settings are the only way.
        if (!granted && !shouldShowRequestPermissionRationale(Manifest.permission.RECORD_AUDIO)) openAppInfo()
        refresh()
    }

    private val askNotifications = registerForActivityResult(RequestPermission()) {}

    override fun onCreate(saved: Bundle?) {
        super.onCreate(saved)
        refresh()
        setContent {
            val dark = when (settings.getString("look")) {
                "light" -> false
                "dark" -> true
                else -> isSystemInDarkTheme()
            }
            LaunchedEffect(dark) {
                val none = android.graphics.Color.TRANSPARENT
                val style = if (dark) SystemBarStyle.dark(none) else SystemBarStyle.light(none, none)
                enableEdgeToEdge(style, style)
            }
            val colors = if (dark) Dark else Light
            CompositionLocalProvider(LocalColors provides colors) {
                Box(Modifier.fillMaxSize().background(colors.page).safeDrawingPadding()) {
                    if (settings.getBoolean("set_up")) Main(this@MainActivity) else Setup(this@MainActivity)
                }
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (intent.hasExtra(UPDATE)) updateTaps++
    }

    override fun onResume() {
        super.onResume()
        refresh()
        visits++
        TypingService.onRunning = ::refresh
    }

    override fun onPause() {
        super.onPause()
        TypingService.onRunning = null
    }

    override fun onWindowFocusChanged(focused: Boolean) {
        super.onWindowFocusChanged(focused)
        // The service may have started a moment after the user came back from turning it on.
        if (focused) refresh()
    }

    fun refresh() {
        state = Core.askObject("state")
        hearing = checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
        typing = TypingService.running
    }

    fun change(name: String, value: Any?) {
        Core.change(name, value)
        refresh()
    }

    fun askMicrophone() = ask.launch(Manifest.permission.RECORD_AUDIO)

    /** For news about updates. Yapadoo only asks by itself once. */
    fun askNotifications(again: Boolean = false) {
        if (Build.VERSION.SDK_INT < 33 || !updatesItself() || !again && updateNotes().getBoolean("asked", false)) return
        updateNotes().edit().putBoolean("asked", true).apply()
        askNotifications.launch(Manifest.permission.POST_NOTIFICATIONS)
    }

    fun openAccessibility() = startActivity(Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS))

    fun openAppInfo() =
        startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))

    companion object {
        const val UPDATE = "update"
    }
}
