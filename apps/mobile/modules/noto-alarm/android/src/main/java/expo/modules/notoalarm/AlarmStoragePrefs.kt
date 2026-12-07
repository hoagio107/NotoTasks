package expo.modules.notoalarm

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import android.util.Log
import org.json.JSONObject

internal data class PersistedAlarmEntry(
  val id: String,
  val timestamp: Long,
  val title: String,
  val isAlarm: Boolean = false,
  val ringtoneUri: String? = null,
  val snoozeMinutes: Int = AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES,
)

internal object AlarmStoragePrefs {
  const val PREFS_NAME = "NotoAlarmPrefs"
  const val DEFAULT_SNOOZE_MINUTES = 5
  private const val KEY_ALARMS_JSON = "scheduled_alarms_json"

  private fun readAlarmMap(context: Context): JSONObject {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_ALARMS_JSON, null) ?: return JSONObject()
    return try {
      JSONObject(raw)
    } catch (_: Exception) {
      JSONObject()
    }
  }

  private fun writeAlarmMap(context: Context, root: JSONObject) {
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    prefs.edit().putString(KEY_ALARMS_JSON, root.toString()).apply()
  }

  private fun entryToJson(entry: PersistedAlarmEntry): JSONObject {
    return JSONObject().apply {
      put("id", entry.id)
      put("timestamp", entry.timestamp)
      put("title", entry.title)
      put("isAlarm", entry.isAlarm)
      if (!entry.ringtoneUri.isNullOrBlank()) {
        put("ringtoneUri", entry.ringtoneUri)
      }
      put("snoozeMinutes", entry.snoozeMinutes)
    }
  }

  @Synchronized
  fun saveAlarm(context: Context, entry: PersistedAlarmEntry) {
    val root = readAlarmMap(context)
    root.put(entry.id, entryToJson(entry))
    writeAlarmMap(context, root)
  }

  @Synchronized
  fun removeAlarm(context: Context, id: String?) {
    if (id.isNullOrBlank()) return
    val root = readAlarmMap(context)
    if (root.has(id)) {
      root.remove(id)
      writeAlarmMap(context, root)
    }
  }

  @Synchronized
  fun readAllAlarms(context: Context): List<PersistedAlarmEntry> {
    val root = readAlarmMap(context)
    val keys = root.keys()
    val list = ArrayList<PersistedAlarmEntry>()
    while (keys.hasNext()) {
      val key = keys.next()
      val obj = root.optJSONObject(key) ?: continue
      val ts = obj.optLong("timestamp", 0L)
      if (ts <= 0L) continue
      val rawUri = obj.optString("ringtoneUri", "")
      list.add(
        PersistedAlarmEntry(
          id = obj.optString("id", key),
          timestamp = ts,
          title = obj.optString("title", "Task Reminder"),
          isAlarm = obj.optBoolean("isAlarm", false),
          ringtoneUri = rawUri.ifBlank { null },
          snoozeMinutes = obj.optInt("snoozeMinutes", DEFAULT_SNOOZE_MINUTES).coerceAtLeast(1),
        )
      )
    }
    return list
  }

  @Synchronized
  fun getScheduledAlarmIds(context: Context): List<String> {
    return readAllAlarms(context).map { it.id }
  }

  fun scheduleSystemAlarm(context: Context, entry: PersistedAlarmEntry) {
    val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
    val intent = Intent(context, AlarmReceiver::class.java).apply {
      putExtra("ALARM_ID", entry.id)
      putExtra("ALARM_TITLE", entry.title)
      putExtra("IS_ALARM", entry.isAlarm)
      putExtra("RINGTONE_URI", entry.ringtoneUri)
      putExtra("SNOOZE_MINUTES", entry.snoozeMinutes)
    }
    val pendingIntent = PendingIntent.getBroadcast(
      context,
      entry.id.hashCode(),
      intent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )

    try {
      val canScheduleExact =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarmManager.canScheduleExactAlarms()

      if (entry.isAlarm && canScheduleExact && Build.VERSION.SDK_INT >= Build.VERSION_CODES.LOLLIPOP) {
        val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
          ?: Intent(context, AlarmActivity::class.java)
        val showPendingIntent = PendingIntent.getActivity(
          context,
          entry.id.hashCode() xor 0x5A5A,
          launchIntent,
          PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val alarmClockInfo = AlarmManager.AlarmClockInfo(entry.timestamp, showPendingIntent)
        alarmManager.setAlarmClock(alarmClockInfo, pendingIntent)
        return
      }

      if (canScheduleExact && Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
        alarmManager.setExactAndAllowWhileIdle(
          AlarmManager.RTC_WAKEUP,
          entry.timestamp,
          pendingIntent
        )
      } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
        alarmManager.setAndAllowWhileIdle(
          AlarmManager.RTC_WAKEUP,
          entry.timestamp,
          pendingIntent
        )
      } else if (canScheduleExact) {
        alarmManager.setExact(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
      } else {
        alarmManager.set(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
      }
    } catch (e: SecurityException) {
      Log.w("NotoAlarm", "Exact alarm permission denied, falling back cleanly", e)
      alarmManager.set(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
    }
  }

  fun cancelSystemAlarm(context: Context, id: String) {
    val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
    val intent = Intent(context, AlarmReceiver::class.java)
    val pendingIntent = PendingIntent.getBroadcast(
      context,
      id.hashCode(),
      intent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
    alarmManager.cancel(pendingIntent)
  }

  @Synchronized
  fun cancelAllAlarms(context: Context) {
    val stored = readAllAlarms(context)
    for (entry in stored) {
      cancelSystemAlarm(context, entry.id)
    }
    val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    prefs.edit().remove(KEY_ALARMS_JSON).apply()
  }

  @Synchronized
  fun rescheduleFutureAlarms(context: Context) {
    val now = System.currentTimeMillis()
    val stored = readAllAlarms(context)
    val updatedRoot = JSONObject()
    for (entry in stored) {
      if (entry.timestamp > now) {
        scheduleSystemAlarm(context, entry)
        updatedRoot.put(entry.id, entryToJson(entry))
      }
    }
    writeAlarmMap(context, updatedRoot)
  }
}
