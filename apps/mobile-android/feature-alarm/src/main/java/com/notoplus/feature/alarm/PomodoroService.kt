package com.notoplus.feature.alarm

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

/**
 * Foreground countdown notification service for Pomodoro (uses native Android Chronometer countdown
 * so the lock screen & status bar tick with zero per-second wakeups).
 */
class PomodoroService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        PomodoroEngine.ensureLoaded(this)
        val st = PomodoroEngine.state.value
        if (st.status != PomodoroStatus.RUNNING || st.endAtMs <= System.currentTimeMillis()) {
            stopSelf()
            return START_NOT_STICKY
        }
        val notif = buildRunningNotification(this, st)
        val started = runCatching {
            val fgsType = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
            } else {
                0
            }
            ServiceCompat.startForeground(this, NOTIF_ID_RUNNING, notif, fgsType)
        }.onFailure { err ->
            Log.w(TAG, "Foreground start restricted, falling back to regular notification", err)
            if (NotificationManagerCompat.from(this).areNotificationsEnabled()) {
                val nm = getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
                runCatching { nm.notify(NOTIF_ID_RUNNING, notif) }
            }
            stopSelf()
        }.isSuccess
        return if (started) START_STICKY else START_NOT_STICKY
    }

    companion object {
        private const val TAG = "NotoPomodoroService"
        const val CHANNEL_RUNNING = "nototasks_pomodoro_running_v1"
        const val CHANNEL_DONE = "nototasks_pomodoro_done_v1"
        const val NOTIF_ID_RUNNING = 79_100
        const val NOTIF_ID_DONE = 79_101
        const val ACTION_PAUSE = "com.notoplus.feature.alarm.POMODORO_PAUSE"
        const val ACTION_RESUME = "com.notoplus.feature.alarm.POMODORO_RESUME"
        const val ACTION_STOP = "com.notoplus.feature.alarm.POMODORO_STOP"
        const val ACTION_COMPLETE = "com.notoplus.feature.alarm.POMODORO_COMPLETE"

        fun startOrUpdate(context: Context, state: PomodoroState) {
            val appCtx = context.applicationContext
            val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.cancel(NOTIF_ID_DONE)
            val intent = Intent(appCtx, PomodoroService::class.java)
            runCatching {
                ContextCompat.startForegroundService(appCtx, intent)
            }.onFailure { err ->
                Log.w(TAG, "startForegroundService failed; posting notification directly", err)
                if (NotificationManagerCompat.from(appCtx).areNotificationsEnabled()) {
                    runCatching { nm.notify(NOTIF_ID_RUNNING, buildRunningNotification(appCtx, state)) }
                }
            }
        }

        fun showPausedNotification(context: Context, state: PomodoroState) {
            val appCtx = context.applicationContext
            appCtx.stopService(Intent(appCtx, PomodoroService::class.java))
            if (!NotificationManagerCompat.from(appCtx).areNotificationsEnabled()) return
            val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(appCtx))
            ensureChannels(nm, s)
            val rem = state.remainingSeconds
            val clock = "%02d:%02d".format(rem / 60, rem % 60)
            val title = state.attachedTaskTitle?.takeIf { it.isNotBlank() } ?: s.tabPomodoro
            val notif = NotificationCompat.Builder(appCtx, CHANNEL_RUNNING)
                .setSmallIcon(R.drawable.ic_notif_alarm)
                .setContentTitle("$title • $clock")
                .setContentText(s.pomodoroPaused)
                .setSilent(true)
                .setOnlyAlertOnce(true)
                .setOngoing(false)
                .setContentIntent(openPomodoroPi(appCtx))
                .addAction(0, s.pomodoroResume, receiverPi(appCtx, 79_211, ACTION_RESUME))
                .addAction(0, s.pomodoroStop, receiverPi(appCtx, 79_212, ACTION_STOP))
                .build()
            runCatching { nm.notify(NOTIF_ID_RUNNING, notif) }
        }

        fun stop(context: Context) {
            val appCtx = context.applicationContext
            appCtx.stopService(Intent(appCtx, PomodoroService::class.java))
            val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            nm.cancel(NOTIF_ID_RUNNING)
        }

        fun postCompletedAlert(context: Context, wasFocus: Boolean, taskTitle: String?) {
            val appCtx = context.applicationContext
            if (!NotificationManagerCompat.from(appCtx).areNotificationsEnabled()) return
            val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(appCtx))
            ensureChannels(nm, s)
            val baseBody = if (wasFocus) s.pomodoroDoneFocusBody else s.pomodoroDoneBreakBody
            val body = if (!taskTitle.isNullOrBlank() && wasFocus) "$taskTitle — $baseBody" else baseBody
            val notif = NotificationCompat.Builder(appCtx, CHANNEL_DONE)
                .setSmallIcon(R.drawable.ic_notif_alarm)
                .setContentTitle(s.pomodoroDoneNotifTitle)
                .setContentText(body)
                .setPriority(NotificationCompat.PRIORITY_HIGH)
                .setCategory(NotificationCompat.CATEGORY_ALARM)
                .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
                .setAutoCancel(true)
                .setContentIntent(openPomodoroPi(appCtx))
                .addAction(0, s.pomodoroStart, receiverPi(appCtx, 79_213, ACTION_RESUME))
                .build()
            runCatching { nm.notify(NOTIF_ID_DONE, notif) }
        }

        private fun buildRunningNotification(ctx: Context, state: PomodoroState): Notification {
            val nm = ctx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(ctx))
            ensureChannels(nm, s)
            val modeLabel = when (state.mode) {
                PomodoroMode.FOCUS -> s.pomodoroRunning
                PomodoroMode.SHORT_BREAK -> s.pomodoroShortBreak
                PomodoroMode.LONG_BREAK -> s.pomodoroLongBreak
            }
            val title = state.attachedTaskTitle?.takeIf { it.isNotBlank() } ?: s.tabPomodoro
            return NotificationCompat.Builder(ctx, CHANNEL_RUNNING)
                .setSmallIcon(R.drawable.ic_notif_alarm)
                .setContentTitle(title)
                .setContentText(modeLabel)
                .setWhen(state.endAtMs)
                .setShowWhen(true)
                .setUsesChronometer(true)
                .setChronometerCountDown(true)
                .setOngoing(true)
                .setSilent(true)
                .setOnlyAlertOnce(true)
                .setCategory(NotificationCompat.CATEGORY_PROGRESS)
                .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
                .setContentIntent(openPomodoroPi(ctx))
                .addAction(0, s.pomodoroPause, receiverPi(ctx, 79_210, ACTION_PAUSE))
                .addAction(0, s.pomodoroStop, receiverPi(ctx, 79_212, ACTION_STOP))
                .build()
        }

        private fun openPomodoroPi(ctx: Context): PendingIntent {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://pomodoro")).apply {
                setPackage(ctx.packageName)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            }
            return PendingIntent.getActivity(ctx, 79_209, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        }

        private fun receiverPi(ctx: Context, reqCode: Int, action: String): PendingIntent {
            val intent = Intent(ctx, PomodoroReceiver::class.java).apply { this.action = action }
            return PendingIntent.getBroadcast(ctx, reqCode, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
        }

        private fun ensureChannels(nm: NotificationManager, s: NotoStrings) {
            if (nm.getNotificationChannel(CHANNEL_RUNNING) == null) {
                val running = NotificationChannel(CHANNEL_RUNNING, s.pomodoroChannelRunning, NotificationManager.IMPORTANCE_LOW).apply {
                    setSound(null, null)
                    enableVibration(false)
                    setShowBadge(false)
                    lockscreenVisibility = Notification.VISIBILITY_PUBLIC
                }
                nm.createNotificationChannel(running)
            }
            if (nm.getNotificationChannel(CHANNEL_DONE) == null) {
                val uri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
                val attrs = AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_NOTIFICATION)
                    .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                    .build()
                val done = NotificationChannel(CHANNEL_DONE, s.pomodoroChannelDone, NotificationManager.IMPORTANCE_HIGH).apply {
                    enableVibration(true)
                    setSound(uri, attrs)
                    lockscreenVisibility = Notification.VISIBILITY_PUBLIC
                }
                nm.createNotificationChannel(done)
            }
        }
    }
}

class PomodoroReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            PomodoroService.ACTION_PAUSE -> PomodoroEngine.pause(context)
            PomodoroService.ACTION_RESUME -> PomodoroEngine.startOrResume(context)
            PomodoroService.ACTION_STOP -> PomodoroEngine.reset(context)
            PomodoroService.ACTION_COMPLETE -> {
                val pending = goAsync()
                val appCtx = context.applicationContext
                val pm = appCtx.getSystemService(Context.POWER_SERVICE) as PowerManager
                val wl = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "NotoPomodoro::Complete")
                wl.acquire(10_000L)
                val handler = CoroutineExceptionHandler { _, err ->
                    Log.e("NotoPomodoroReceiver", "Unhandled error finishing Pomodoro", err)
                }
                CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
                    try {
                        PomodoroEngine.handleTimerFinished(appCtx, postNotification = true, persistInline = true)
                    } finally {
                        if (wl.isHeld) runCatching { wl.release() }
                        pending.finish()
                    }
                }
            }
        }
    }
}
