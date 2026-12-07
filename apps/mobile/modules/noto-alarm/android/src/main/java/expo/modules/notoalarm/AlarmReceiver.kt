package expo.modules.notoalarm

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.media.AudioAttributes
import android.media.RingtoneManager
import android.os.Build
import android.os.PowerManager
import android.util.Log
import androidx.core.app.NotificationCompat

class AlarmReceiver : BroadcastReceiver() {
  companion object {
    const val ALARM_CHANNEL_ID = "noto_task_alarms_channel_v2"
    private const val ALARM_CHANNEL_NAME = "Task Alarm Clock"
    const val REMINDER_CHANNEL_ID = "noto_task_reminders_channel"
    private const val REMINDER_CHANNEL_NAME = "Task Reminders"
  }

  private fun ensureAlarmChannel(manager: NotificationManager) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    if (manager.getNotificationChannel(ALARM_CHANNEL_ID) != null) return

    val channel = NotificationChannel(
      ALARM_CHANNEL_ID,
      ALARM_CHANNEL_NAME,
      NotificationManager.IMPORTANCE_HIGH
    ).apply {
      description = "Full-screen alarm clock notifications for tasks"
      enableVibration(false)
      setSound(null, null)
      lockscreenVisibility = Notification.VISIBILITY_PUBLIC
    }
    manager.createNotificationChannel(channel)
  }

  private fun ensureReminderChannel(manager: NotificationManager) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    if (manager.getNotificationChannel(REMINDER_CHANNEL_ID) != null) return

    val notifUri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_NOTIFICATION)
    val audioAttrs = AudioAttributes.Builder()
      .setUsage(AudioAttributes.USAGE_NOTIFICATION)
      .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
      .build()

    val channel = NotificationChannel(
      REMINDER_CHANNEL_ID,
      REMINDER_CHANNEL_NAME,
      NotificationManager.IMPORTANCE_HIGH
    ).apply {
      description = "Standard task reminder notifications"
      enableVibration(true)
      setSound(notifUri, audioAttrs)
      lockscreenVisibility = Notification.VISIBILITY_PUBLIC
    }
    manager.createNotificationChannel(channel)
  }

  override fun onReceive(context: Context, intent: Intent) {
    val alarmId = intent.getStringExtra("ALARM_ID") ?: "default_alarm"
    val alarmTitle = intent.getStringExtra("ALARM_TITLE") ?: "NotoTasks"
    val isAlarm = intent.getBooleanExtra("IS_ALARM", false)
    val ringtoneUri = intent.getStringExtra("RINGTONE_URI")
    val snoozeMinutes = intent.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
      .coerceAtLeast(1)

    Log.d("NotoAlarm", "Reminder Received! ID=$alarmId, Title=$alarmTitle, isAlarm=$isAlarm")
    AlarmStoragePrefs.removeAlarm(context, alarmId)

    val notificationManager =
      context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    val smallIcon = context.applicationInfo.icon.takeIf { it != 0 }
      ?: android.R.drawable.ic_lock_idle_alarm
    val notificationId = alarmId.hashCode()

    if (!isAlarm) {
      postStandardReminder(context, notificationManager, notificationId, smallIcon, alarmTitle)
      return
    }

    val powerManager = context.getSystemService(Context.POWER_SERVICE) as PowerManager
    val wakeLock = powerManager.newWakeLock(
      PowerManager.PARTIAL_WAKE_LOCK,
      "NotoAlarm::WakeLock"
    )
    wakeLock.acquire(8000L)

    AlarmSoundPlayer.start(context, ringtoneUri, shouldVibrate = true)

    val activityIntent = Intent(context, AlarmActivity::class.java).apply {
      putExtra("ALARM_ID", alarmId)
      putExtra("ALARM_TITLE", alarmTitle)
      putExtra("RINGTONE_URI", ringtoneUri)
      putExtra("SNOOZE_MINUTES", snoozeMinutes)
      addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
    }

    val fullScreenPendingIntent = PendingIntent.getActivity(
      context,
      notificationId,
      activityIntent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )

    val snoozePendingIntent = buildActionIntent(
      context,
      notificationId xor 0x1111,
      AlarmActionReceiver.ACTION_SNOOZE,
      alarmId,
      alarmTitle,
      ringtoneUri,
      snoozeMinutes
    )
    val dismissPendingIntent = buildActionIntent(
      context,
      notificationId xor 0x2222,
      AlarmActionReceiver.ACTION_DISMISS,
      alarmId,
      alarmTitle,
      ringtoneUri,
      snoozeMinutes
    )

    ensureAlarmChannel(notificationManager)

    val notification = NotificationCompat.Builder(context, ALARM_CHANNEL_ID)
      .setSmallIcon(smallIcon)
      .setContentTitle(alarmTitle)
      .setContentText("Báo thức công việc · NotoTasks")
      .setPriority(NotificationCompat.PRIORITY_MAX)
      .setCategory(NotificationCompat.CATEGORY_ALARM)
      .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
      .setAutoCancel(false)
      .setOngoing(true)
      .setContentIntent(fullScreenPendingIntent)
      .setFullScreenIntent(fullScreenPendingIntent, true)
      .addAction(0, "Báo lại ${snoozeMinutes}p", snoozePendingIntent)
      .addAction(0, "Dừng báo thức", dismissPendingIntent)
      .build()

    try {
      notificationManager.notify(notificationId, notification)
    } catch (e: SecurityException) {
      Log.w("NotoAlarm", "POST_NOTIFICATIONS permission not granted", e)
    }

    try {
      context.startActivity(activityIntent)
    } catch (e: Exception) {
      Log.d("NotoAlarm", "Background startActivity deferred to fullScreenIntent notification", e)
    }
  }

  private fun buildActionIntent(
    context: Context,
    requestCode: Int,
    action: String,
    alarmId: String,
    alarmTitle: String,
    ringtoneUri: String?,
    snoozeMinutes: Int,
  ): PendingIntent {
    val actionIntent = Intent(context, AlarmActionReceiver::class.java).apply {
      this.action = action
      putExtra("ALARM_ID", alarmId)
      putExtra("ALARM_TITLE", alarmTitle)
      putExtra("RINGTONE_URI", ringtoneUri)
      putExtra("SNOOZE_MINUTES", snoozeMinutes)
    }
    return PendingIntent.getBroadcast(
      context,
      requestCode,
      actionIntent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
  }

  private fun postStandardReminder(
    context: Context,
    notificationManager: NotificationManager,
    notificationId: Int,
    smallIcon: Int,
    alarmTitle: String,
  ) {
    ensureReminderChannel(notificationManager)
    val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
    val contentIntent = launchIntent?.let {
      PendingIntent.getActivity(
        context,
        notificationId,
        it,
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
      )
    }

    val notification = NotificationCompat.Builder(context, REMINDER_CHANNEL_ID)
      .setSmallIcon(smallIcon)
      .setContentTitle(alarmTitle)
      .setContentText("Nhắc nhở công việc · NotoTasks")
      .setPriority(NotificationCompat.PRIORITY_HIGH)
      .setCategory(NotificationCompat.CATEGORY_REMINDER)
      .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
      .setAutoCancel(true)
      .apply {
        if (contentIntent != null) setContentIntent(contentIntent)
      }
      .build()

    try {
      notificationManager.notify(notificationId, notification)
    } catch (e: SecurityException) {
      Log.w("NotoAlarm", "POST_NOTIFICATIONS permission not granted", e)
    }
  }
}
