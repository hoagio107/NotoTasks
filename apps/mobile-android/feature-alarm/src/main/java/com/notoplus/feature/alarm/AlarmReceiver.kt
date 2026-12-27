package com.notoplus.feature.alarm

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.net.Uri
import android.os.PowerManager
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

class AlarmReceiver : BroadcastReceiver() {
    companion object {
        const val ALARM_CHANNEL_ID = "noto_task_alarms_channel_v2"
        const val REMINDER_CHANNEL_ID = "noto_task_reminders_channel"
        private const val TAG = "NotoAlarmReceiver"
    }

    private fun ensureAlarmChannel(manager: NotificationManager, s: NotoStrings) {
        if (manager.getNotificationChannel(ALARM_CHANNEL_ID) != null) return
        val channel = NotificationChannel(
            ALARM_CHANNEL_ID,
            s.alarmBadge,
            NotificationManager.IMPORTANCE_HIGH,
        ).apply {
            description = s.alarmLockTitle
            enableVibration(false)
            setSound(null, null)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        manager.createNotificationChannel(channel)
    }

    private fun ensureReminderChannel(manager: NotificationManager, s: NotoStrings) {
        if (manager.getNotificationChannel(REMINDER_CHANNEL_ID) != null) return
        val notifUri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
        val audioAttrs = AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_NOTIFICATION)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()
        val channel = NotificationChannel(
            REMINDER_CHANNEL_ID,
            s.remindersLabel,
            NotificationManager.IMPORTANCE_HIGH,
        ).apply {
            description = s.alarmDefaultTitle
            enableVibration(true)
            setSound(notifUri, audioAttrs)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        manager.createNotificationChannel(channel)
    }

    override fun onReceive(context: Context, intent: Intent) {
        val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(context))
        val alarmId = intent.getStringExtra("ALARM_ID") ?: "default_alarm"
        val alarmTitle = intent.getStringExtra("ALARM_TITLE")?.takeIf { it.isNotBlank() } ?: s.alarmDefaultTitle
        val isAlarm = intent.getBooleanExtra("IS_ALARM", false)
        val ringtoneUri = intent.getStringExtra("RINGTONE_URI")
        val snoozeMinutes = intent.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
            .coerceAtLeast(1)

        AlarmStoragePrefs.removeAlarm(context, alarmId)
        val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        val notificationId = alarmId.hashCode()

        if (!isAlarm) {
            postStandardReminder(context, nm, notificationId, alarmId, alarmTitle, snoozeMinutes, s)
            markTriggeredInBackground(context, alarmId, snoozeMinutes)
            return
        }

        val pm = context.getSystemService(Context.POWER_SERVICE) as PowerManager
        val wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "NotoAlarm::WakeLock")
        wakeLock.acquire(8_000L)
        try {
            val activityIntent = Intent(context, AlarmActivity::class.java).apply {
                putExtra("ALARM_ID", alarmId)
                putExtra("ALARM_TITLE", alarmTitle)
                putExtra("RINGTONE_URI", ringtoneUri)
                putExtra("SNOOZE_MINUTES", snoozeMinutes)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            }
            val fullScreenPi = PendingIntent.getActivity(
                context,
                notificationId,
                activityIntent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            val snoozePi = buildActionIntent(
                context, notificationId xor 0x1111, AlarmActionReceiver.ACTION_SNOOZE,
                alarmId, alarmTitle, true, ringtoneUri, snoozeMinutes,
            )
            val dismissPi = buildActionIntent(
                context, notificationId xor 0x2222, AlarmActionReceiver.ACTION_DISMISS,
                alarmId, alarmTitle, true, ringtoneUri, snoozeMinutes,
            )
            val completePi = buildActionIntent(
                context, notificationId xor 0x3333, AlarmActionReceiver.ACTION_COMPLETE,
                alarmId, alarmTitle, true, ringtoneUri, snoozeMinutes,
            )

            ensureAlarmChannel(nm, s)
            val notification = NotificationCompat.Builder(context, ALARM_CHANNEL_ID)
                .setSmallIcon(R.drawable.ic_notif_alarm)
                .setContentTitle(alarmTitle)
                .setContentText(s.alarmLockTitle)
                .setPriority(NotificationCompat.PRIORITY_MAX)
                .setCategory(NotificationCompat.CATEGORY_ALARM)
                .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
                .setAutoCancel(false)
                .setOngoing(true)
                .setDeleteIntent(dismissPi)
                .setContentIntent(fullScreenPi)
                .setFullScreenIntent(fullScreenPi, true)
                .addAction(0, s.alarmCompleteTask, completePi)
                .addAction(0, "${s.alarmSnooze10m} ${snoozeMinutes}m", snoozePi)
                .addAction(0, s.alarmDismiss, dismissPi)
                .build()

            val notificationsAllowed = NotificationManagerCompat.from(context).areNotificationsEnabled()
            val posted = notificationsAllowed && runCatching { nm.notify(notificationId, notification) }
                .onFailure { Log.w(TAG, "POST_NOTIFICATIONS denied or failed", it) }
                .isSuccess
            if (posted) {
                AlarmSoundPlayer.start(context, ringtoneUri, shouldVibrate = true)
                AlarmSyncCoordinator.emitRingingAlarm(
                    RingingAlarmEvent(alarmId, alarmTitle, ringtoneUri, snoozeMinutes),
                )
            } else {
                Log.w(TAG, "Skipping looping alarm audio because notification could not be posted")
            }
        } finally {
            if (wakeLock.isHeld) {
                runCatching { wakeLock.release() }
            }
        }
    }

    private fun markTriggeredInBackground(context: Context, alarmId: String, snoozeMinutes: Int) {
        val pending = goAsync()
        val appCtx = context.applicationContext
        val handler = CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Failed to mark reminder triggered", err)
        }
        CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
            try {
                runCatching {
                    NotoCoreRuntime.tasksEngine(appCtx).handleAlarmAction(alarmId, "MARK_TRIGGERED", snoozeMinutes)
                    AlarmSyncCoordinator.syncFromRust(appCtx)
                }.onFailure { Log.w(TAG, "markTriggered failed for $alarmId", it) }
            } finally {
                pending.finish()
            }
        }
    }

    private fun buildActionIntent(
        context: Context,
        requestCode: Int,
        action: String,
        alarmId: String,
        alarmTitle: String,
        isAlarm: Boolean,
        ringtoneUri: String?,
        snoozeMinutes: Int,
    ): PendingIntent {
        val actionIntent = Intent(context, AlarmActionReceiver::class.java).apply {
            this.action = action
            putExtra("ALARM_ID", alarmId)
            putExtra("ALARM_TITLE", alarmTitle)
            putExtra("IS_ALARM", isAlarm)
            putExtra("RINGTONE_URI", ringtoneUri)
            putExtra("SNOOZE_MINUTES", snoozeMinutes)
        }
        return PendingIntent.getBroadcast(
            context,
            requestCode,
            actionIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun postStandardReminder(
        context: Context,
        nm: NotificationManager,
        notificationId: Int,
        alarmId: String,
        alarmTitle: String,
        snoozeMinutes: Int,
        s: NotoStrings,
    ) {
        ensureReminderChannel(nm, s)
        val taskId = alarmId.substringBefore("::")
        val deepLinkIntent = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://task/${Uri.encode(taskId)}")).apply {
            setPackage(context.packageName)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        val contentIntent = PendingIntent.getActivity(
            context,
            notificationId,
            deepLinkIntent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val completePi = buildActionIntent(
            context, notificationId xor 0x3333, AlarmActionReceiver.ACTION_COMPLETE,
            alarmId, alarmTitle, false, null, snoozeMinutes,
        )
        val snoozePi = buildActionIntent(
            context, notificationId xor 0x1111, AlarmActionReceiver.ACTION_SNOOZE,
            alarmId, alarmTitle, false, null, snoozeMinutes,
        )
        val dismissPi = buildActionIntent(
            context, notificationId xor 0x2222, AlarmActionReceiver.ACTION_DISMISS,
            alarmId, alarmTitle, false, null, snoozeMinutes,
        )
        val notification = NotificationCompat.Builder(context, REMINDER_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_notif_alarm)
            .setContentTitle(alarmTitle)
            .setContentText(s.alarmDefaultTitle)
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .setCategory(NotificationCompat.CATEGORY_REMINDER)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setAutoCancel(true)
            .setContentIntent(contentIntent)
            .setDeleteIntent(dismissPi)
            .addAction(0, s.alarmCompleteTask, completePi)
            .addAction(0, "${s.alarmSnooze10m} ${snoozeMinutes}m", snoozePi)
            .build()
        runCatching { nm.notify(notificationId, notification) }
            .onFailure { Log.w(TAG, "Failed to post standard reminder notification", it) }
    }
}
