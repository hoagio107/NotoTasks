package expo.modules.notoalarm

import android.Manifest
import android.app.AlarmManager
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.RingtoneManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.ContextCompat
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition

class NotoAlarmModule : Module() {
  private fun scheduleEntry(
    context: Context,
    id: String,
    timestamp: Double,
    title: String?,
    isAlarm: Boolean?,
    ringtoneUri: String?,
    snoozeMinutes: Int?,
  ) {
    val entry = PersistedAlarmEntry(
      id = id,
      timestamp = timestamp.toLong(),
      title = title ?: "Task Reminder",
      isAlarm = isAlarm ?: false,
      ringtoneUri = ringtoneUri?.ifBlank { null },
      snoozeMinutes = (snoozeMinutes ?: AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES).coerceAtLeast(1),
    )
    AlarmStoragePrefs.saveAlarm(context, entry)
    AlarmStoragePrefs.scheduleSystemAlarm(context, entry)
  }

  override fun definition() = ModuleDefinition {
    Name("NotoAlarm")

    Function("setAlarm") {
      id: String,
      timestamp: Double,
      title: String?,
      isAlarm: Boolean?,
      ringtoneUri: String?,
      snoozeMinutes: Int?,
      ->
      val context = appContext.reactContext ?: return@Function
      scheduleEntry(context, id, timestamp, title, isAlarm, ringtoneUri, snoozeMinutes)
    }

    Function("scheduleAlarm") {
      id: String,
      timestamp: Double,
      title: String?,
      isAlarm: Boolean?,
      ringtoneUri: String?,
      snoozeMinutes: Int?,
      ->
      val context = appContext.reactContext ?: return@Function
      scheduleEntry(context, id, timestamp, title, isAlarm, ringtoneUri, snoozeMinutes)
    }

    Function("cancelAlarm") { id: String ->
      val context = appContext.reactContext ?: return@Function
      AlarmStoragePrefs.removeAlarm(context, id)
      AlarmStoragePrefs.cancelSystemAlarm(context, id)
    }

    Function("cancelAllAlarms") {
      val context = appContext.reactContext
      if (context != null) {
        AlarmStoragePrefs.cancelAllAlarms(context)
      }
    }

    Function("getScheduledAlarmIds") {
      val context = appContext.reactContext ?: return@Function emptyList<String>()
      return@Function AlarmStoragePrefs.getScheduledAlarmIds(context)
    }

    Function("startAlarmSound") { ringtoneUri: String?, shouldVibrate: Boolean? ->
      val context = appContext.reactContext ?: return@Function
      AlarmSoundPlayer.start(context, ringtoneUri, shouldVibrate ?: true)
    }

    Function("stopAlarmSound") {
      AlarmSoundPlayer.stop()
    }

    Function("getAvailableAlarmRingtones") {
      val context = appContext.reactContext ?: return@Function emptyList<Map<String, String>>()
      val results = ArrayList<Map<String, String>>()
      try {
        val manager = RingtoneManager(context).apply {
          setType(RingtoneManager.TYPE_ALARM)
        }
        val cursor = manager.cursor
        if (cursor != null) {
          var pos = 0
          while (cursor.moveToNext()) {
            val title = cursor.getString(RingtoneManager.TITLE_COLUMN_INDEX) ?: "Alarm ${pos + 1}"
            val uri = manager.getRingtoneUri(pos)?.toString()
            if (!uri.isNullOrBlank()) {
              results.add(mapOf("uri" to uri, "title" to title))
            }
            pos += 1
          }
        }
      } catch (_: Exception) {
        // Fallback to empty list if device blocks ringtone enumeration.
      }
      return@Function results
    }

    Function("getAlarmPermissionStatus") {
      val context = appContext.reactContext ?: return@Function mapOf(
        "canScheduleExactAlarms" to false,
        "hasNotificationPermission" to false,
        "canUseFullScreenIntent" to false,
      )
      val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
      val notificationManager =
        context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager

      val canScheduleExact =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarmManager.canScheduleExactAlarms()
      val hasNotifPerm =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU ||
          ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.POST_NOTIFICATIONS
          ) == PackageManager.PERMISSION_GRANTED
      val canFullScreen =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE ||
          notificationManager.canUseFullScreenIntent()

      return@Function mapOf(
        "canScheduleExactAlarms" to canScheduleExact,
        "hasNotificationPermission" to hasNotifPerm,
        "canUseFullScreenIntent" to canFullScreen,
      )
    }

    Function("openExactAlarmSettings") {
      val context = appContext.reactContext
      if (context != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val intent = Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM).apply {
          data = Uri.parse("package:${context.packageName}")
          addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
      }
    }

    Function("openFullScreenIntentSettings") {
      val context = appContext.reactContext
      if (context != null && Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
        val intent = Intent(Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT).apply {
          data = Uri.parse("package:${context.packageName}")
          addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
      }
    }

    Function("triggerTestAlarm") { title: String?, ringtoneUri: String?, snoozeMinutes: Int? ->
      val context = appContext.reactContext ?: return@Function
      val intent = Intent(context, AlarmActivity::class.java).apply {
        putExtra("ALARM_ID", "noto_test_alarm")
        putExtra("ALARM_TITLE", title ?: "Thử chuông báo thức NotoTasks")
        putExtra("RINGTONE_URI", ringtoneUri)
        putExtra("SNOOZE_MINUTES", (snoozeMinutes ?: AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES).coerceAtLeast(1))
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
      }
      context.startActivity(intent)
    }
  }
}
