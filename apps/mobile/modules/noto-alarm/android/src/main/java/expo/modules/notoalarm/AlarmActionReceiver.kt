package expo.modules.notoalarm

import android.app.NotificationManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class AlarmActionReceiver : BroadcastReceiver() {
  companion object {
    const val ACTION_DISMISS = "expo.modules.notoalarm.ACTION_DISMISS"
    const val ACTION_SNOOZE = "expo.modules.notoalarm.ACTION_SNOOZE"
  }

  override fun onReceive(context: Context, intent: Intent) {
    val alarmId = intent.getStringExtra("ALARM_ID") ?: return
    val alarmTitle = intent.getStringExtra("ALARM_TITLE") ?: "NotoTasks"
    val ringtoneUri = intent.getStringExtra("RINGTONE_URI")
    val snoozeMinutes = intent.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
      .coerceAtLeast(1)
    val isSnooze = intent.action == ACTION_SNOOZE

    AlarmSoundPlayer.stop()

    val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    nm.cancel(alarmId.hashCode())

    if (isSnooze) {
      val snoozeTriggerAt = System.currentTimeMillis() + snoozeMinutes * 60_000L
      val snoozedEntry = PersistedAlarmEntry(
        id = alarmId,
        timestamp = snoozeTriggerAt,
        title = alarmTitle,
        isAlarm = true,
        ringtoneUri = ringtoneUri,
        snoozeMinutes = snoozeMinutes,
      )
      AlarmStoragePrefs.saveAlarm(context, snoozedEntry)
      AlarmStoragePrefs.scheduleSystemAlarm(context, snoozedEntry)
    }

    try {
      val serviceIntent = Intent(context.applicationContext, AlarmHeadlessJsTaskService::class.java).apply {
        putExtra("ALARM_ID", alarmId)
        putExtra("ACTION", if (isSnooze) "SNOOZE" else "DISMISS")
      }
      context.applicationContext.startService(serviceIntent)
    } catch (_: Exception) {
      // Ignore background service start restriction if app process is restricted.
    }
  }
}
