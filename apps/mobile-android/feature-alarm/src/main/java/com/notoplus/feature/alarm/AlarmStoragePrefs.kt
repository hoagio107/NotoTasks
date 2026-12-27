package com.notoplus.feature.alarm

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
    const val DEFAULT_SNOOZE_MINUTES = 10
    private const val KEY_ALARMS_JSON = "scheduled_alarms_json"
    private const val TAG = "NotoAlarmPrefs"

    private fun readAlarmMap(context: Context): JSONObject {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val raw = prefs.getString(KEY_ALARMS_JSON, null) ?: return JSONObject()
        return runCatching { JSONObject(raw) }.getOrDefault(JSONObject())
    }

    private fun writeAlarmMap(context: Context, root: JSONObject) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_ALARMS_JSON, root.toString())
            .apply()
    }

    internal fun entryToJson(entry: PersistedAlarmEntry): JSONObject = JSONObject().apply {
        put("id", entry.id)
        put("timestamp", entry.timestamp)
        put("title", entry.title)
        put("isAlarm", entry.isAlarm)
        if (!entry.ringtoneUri.isNullOrBlank()) put("ringtoneUri", entry.ringtoneUri)
        put("snoozeMinutes", entry.snoozeMinutes)
    }

    internal fun parseEntries(root: JSONObject): List<PersistedAlarmEntry> {
        val keys = root.keys()
        val list = ArrayList<PersistedAlarmEntry>()
        while (keys.hasNext()) {
            val key = keys.next()
            val obj = root.optJSONObject(key) ?: continue
            val ts = obj.optLong("timestamp", 0L)
            if (ts <= 0L) continue
            list.add(
                PersistedAlarmEntry(
                    id = obj.optString("id", key),
                    timestamp = ts,
                    title = obj.optString("title", "Task Reminder"),
                    isAlarm = obj.optBoolean("isAlarm", false),
                    ringtoneUri = obj.optString("ringtoneUri", "").ifBlank { null },
                    snoozeMinutes = obj.optInt("snoozeMinutes", DEFAULT_SNOOZE_MINUTES).coerceAtLeast(1),
                ),
            )
        }
        return list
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
    fun readAllAlarms(context: Context): List<PersistedAlarmEntry> = parseEntries(readAlarmMap(context))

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
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        try {
            val canExact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarmManager.canScheduleExactAlarms()
            val useAlarmClock = canExact && (entry.isAlarm || AlarmReliabilityHelper.readHighPriorityReminders(context))
            if (useAlarmClock) {
                val launchIntent = context.packageManager.getLaunchIntentForPackage(context.packageName)
                    ?: Intent(context, AlarmActivity::class.java)
                val showPi = PendingIntent.getActivity(
                    context,
                    entry.id.hashCode() xor 0x5A5A,
                    launchIntent,
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
                )
                alarmManager.setAlarmClock(AlarmManager.AlarmClockInfo(entry.timestamp, showPi), pendingIntent)
                return
            }
            if (canExact) {
                alarmManager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
            } else {
                alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
            }
        } catch (err: SecurityException) {
            Log.w(TAG, "Exact alarm permission denied, using inexact fallback", err)
            alarmManager.set(AlarmManager.RTC_WAKEUP, entry.timestamp, pendingIntent)
        }
    }

    fun cancelSystemAlarm(context: Context, id: String) {
        val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val pendingIntent = PendingIntent.getBroadcast(
            context,
            id.hashCode(),
            Intent(context, AlarmReceiver::class.java),
            PendingIntent.FLAG_NO_CREATE or PendingIntent.FLAG_IMMUTABLE,
        ) ?: return
        alarmManager.cancel(pendingIntent)
        pendingIntent.cancel()
    }

    @Synchronized
    fun rescheduleFutureAlarms(context: Context) {
        val now = System.currentTimeMillis()
        val updated = JSONObject()
        for (entry in readAllAlarms(context)) {
            if (entry.timestamp > now) {
                scheduleSystemAlarm(context, entry)
                updated.put(entry.id, entryToJson(entry))
            }
        }
        writeAlarmMap(context, updated)
    }
}
