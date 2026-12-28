package io.github.webhookstudios.cocoon.convert

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import io.github.webhookstudios.cocoon.R
import io.github.webhookstudios.cocoon.ui.MainActivity
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch

/** Keeps a round of conversions going while Cocoon is out of sight, with its progress in a notification. */
class ConvertService : Service() {
    private var watch: Job? = null

    /** Keeps the processor running with the screen off, only while files are converting. */
    private var awake: PowerManager.WakeLock? = null

    private fun stayAwake() {
        if (awake?.isHeld == true) return
        awake = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "Cocoon:converting")
            .apply { setReferenceCounted(false); acquire(6 * 60 * 60 * 1000L) }
    }

    private fun sleep() {
        awake?.takeIf { it.isHeld }?.release()
        awake = null
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val nm = getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CHANNEL, getString(R.string.channel_converting), NotificationManager.IMPORTANCE_LOW))
        val type = if (Build.VERSION.SDK_INT >= 35) ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROCESSING else ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
        startForeground(ID, note(null, 0), type)
        stayAwake()
        watch?.cancel()
        watch = Converter.scope.launch {
            Converter.state.collectLatest { s ->
                if (s.phase != Phase.Running) {
                    sleep()
                    ServiceCompat.stopForeground(this@ConvertService, ServiceCompat.STOP_FOREGROUND_REMOVE)
                    stopSelf()
                    return@collectLatest
                }
                nm.notify(ID, note(s.progress, s.count))
            }
        }
        return START_NOT_STICKY
    }

    private fun note(progress: Float?, count: Int): Notification {
        val open = PendingIntent.getActivity(this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_cocoon)
            .setContentTitle(if (count == 1) "Converting 1 file" else "Converting $count files")
            .setProgress(100, ((progress ?: 0f) * 100).toInt(), progress == null)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(open)
            .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
            .build()
    }

    override fun onDestroy() {
        watch?.cancel()
        sleep()
        super.onDestroy()
    }

    companion object {
        const val CHANNEL = "converting"
        const val ID = 1
    }
}
