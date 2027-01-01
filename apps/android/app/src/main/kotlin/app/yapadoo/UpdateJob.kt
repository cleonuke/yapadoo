package app.yapadoo

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import org.json.JSONException
import java.io.IOException
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

private const val CHANNEL = "updates"

/** Looks for a new version once a day, also when Yapadoo isn't open, and tells the user once about each. */
class UpdateJob : JobService() {
    override fun onStartJob(job: JobParameters): Boolean {
        if (!updatesItself() || !Core.askObject("state").getJSONObject("settings").getBoolean("check_updates")) return false
        thread {
            try {
                newerVersion()?.let(::tell)
            } catch (_: IOException) {
                // Tomorrow is soon enough.
            } catch (_: JSONException) {
            }
            jobFinished(job, false)
        }
        return true
    }

    override fun onStopJob(job: JobParameters) = false

    private fun tell(update: Found) {
        val manager = getSystemService(NotificationManager::class.java)
        if (updateNotes().getInt("told", 0) >= update.code || !manager.areNotificationsEnabled()) return
        // Low: no sound, and nothing pops up.
        manager.createNotificationChannel(NotificationChannel(CHANNEL, "New versions", NotificationManager.IMPORTANCE_LOW))
        val open = Intent(this, MainActivity::class.java).putExtra(MainActivity.UPDATE, true)
        manager.notify(
            ID,
            Notification.Builder(this, CHANNEL)
                .setSmallIcon(R.drawable.icon_note)
                .setContentTitle("Yapadoo ${update.version} is out")
                .setContentText("Tap to update")
                .setContentIntent(PendingIntent.getActivity(this, ID, open, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE))
                .setAutoCancel(true)
                .build(),
        )
        updateNotes().edit().putInt("told", update.code).apply()
    }

    companion object {
        private const val ID = 1

        /** The typing service starts Yapadoo with the phone, so this doesn't have to outlast a restart. */
        fun schedule(context: Context) {
            val jobs = context.getSystemService(JobScheduler::class.java)
            if (!context.updatesItself() || jobs.getPendingJob(ID) != null) return
            jobs.schedule(
                JobInfo.Builder(ID, ComponentName(context, UpdateJob::class.java))
                    .setPeriodic(TimeUnit.DAYS.toMillis(1))
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                    .build(),
            )
        }
    }
}
