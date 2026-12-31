package com.notoplus.feature.alarm

import android.app.AlarmManager
import android.app.NotificationManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.media.RingtoneManager
import android.os.Build
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class RingingAlarmEvent(
    val alarmId: String,
    val title: String,
    val ringtoneUri: String?,
    val snoozeMinutes: Int,
)

class AlarmActionReceiver : BroadcastReceiver() {
    companion object {
        const val ACTION_DISMISS = "com.notoplus.feature.alarm.ACTION_DISMISS"
        const val ACTION_SNOOZE = "com.notoplus.feature.alarm.ACTION_SNOOZE"
        const val ACTION_COMPLETE = "com.notoplus.feature.alarm.ACTION_COMPLETE"
        const val ACTION_ALARM_MUTATED = "com.notoplus.feature.alarm.ACTION_ALARM_MUTATED"
        private const val TAG = "NotoAlarmAction"

        internal fun mapActionToRust(action: String?): String = when (action) {
            ACTION_SNOOZE -> "SNOOZE"
            ACTION_COMPLETE -> "COMPLETE"
            else -> "DISMISS"
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        val alarmId = intent.getStringExtra("ALARM_ID") ?: return
        val alarmTitle = intent.getStringExtra("ALARM_TITLE") ?: "NotoTasks"
        val isAlarm = intent.getBooleanExtra("IS_ALARM", true)
        val ringtoneUri = intent.getStringExtra("RINGTONE_URI")
        val snoozeMinutes = intent.getIntExtra("SNOOZE_MINUTES", AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES)
            .coerceAtLeast(1)
        val rustAction = mapActionToRust(intent.action)

        AlarmSoundPlayer.stop()
        AlarmSyncCoordinator.clearRingingAlarm(alarmId)
        (context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager).cancel(alarmId.hashCode())
        if (rustAction == "COMPLETE") {
            AlarmSyncCoordinator.cancelAlarmsForTask(context, alarmId.substringBefore("::"))
        }

        if (rustAction == "SNOOZE") {
            val snoozed = PersistedAlarmEntry(
                id = alarmId,
                timestamp = System.currentTimeMillis() + snoozeMinutes * 60_000L,
                title = alarmTitle,
                isAlarm = isAlarm,
                ringtoneUri = ringtoneUri,
                snoozeMinutes = snoozeMinutes,
            )
            AlarmStoragePrefs.saveAlarm(context, snoozed)
            AlarmStoragePrefs.scheduleSystemAlarm(context, snoozed)
        }

        val pending = goAsync()
        val appCtx = context.applicationContext
        val handler = CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Unhandled error processing alarm action=$rustAction", err)
        }
        CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
            try {
                runCatching {
                    NotoCoreRuntime.tasksEngine(appCtx).handleAlarmAction(alarmId, rustAction, snoozeMinutes)
                    AlarmSyncCoordinator.syncFromRust(appCtx)
                    NotoCoreRuntime.notifyTasksChangedExternally()
                    val directSync = AlarmSyncCoordinator.onAlarmActionSyncCallback
                    if (directSync != null) {
                        directSync.invoke(appCtx)
                    } else {
                        AlarmSyncCoordinator.onTasksMutatedCallback?.invoke(appCtx)
                    }
                }.onFailure { err ->
                    Log.e(TAG, "Alarm action=$rustAction failed for id=$alarmId", err)
                }
            } finally {
                pending.finish()
            }
        }
    }
}

class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action ?: return
        val match = action == Intent.ACTION_BOOT_COMPLETED ||
            action == Intent.ACTION_MY_PACKAGE_REPLACED ||
            action == Intent.ACTION_TIME_CHANGED ||
            action == "android.intent.action.TIME_SET" ||
            action == Intent.ACTION_TIMEZONE_CHANGED ||
            action == AlarmManager.ACTION_SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED ||
            action == AlarmReliabilityHelper.ACTION_RESYNC_ALARMS
        if (!match) return

        val pending = goAsync()
        val appCtx = context.applicationContext
        val handler = CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Unhandled error rescheduling alarms on $action", err)
        }
        CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
            try {
                runCatching {
                    AlarmStoragePrefs.rescheduleFutureAlarms(appCtx)
                    NotoCoreRuntime.tasksEngine(appCtx).reloadFromDisk()
                    AlarmSyncCoordinator.syncFromRust(appCtx)
                }.onFailure { err ->
                    Log.e(TAG, "Boot/time alarm sync failed", err)
                }
            } finally {
                pending.finish()
            }
        }
    }

    private companion object {
        const val TAG = "NotoBootReceiver"
    }
}

/**
 * Synchronizes Android AlarmManager schedules directly from Rust `TasksMobileEngine`.
 */
object AlarmSyncCoordinator {
    private const val TAG = "NotoAlarmSync"
    private val syncLock = Any()

    private val _activeRingingAlarm = MutableStateFlow<RingingAlarmEvent?>(null)
    val activeRingingAlarm: StateFlow<RingingAlarmEvent?> = _activeRingingAlarm.asStateFlow()

    fun emitRingingAlarm(event: RingingAlarmEvent) {
        _activeRingingAlarm.value = event
    }

    fun clearRingingAlarm(alarmId: String? = null) {
        _activeRingingAlarm.update { cur ->
            if (alarmId == null || cur?.alarmId == alarmId) null else cur
        }
    }

    fun cancelAlarmsForTask(context: Context, taskId: String) {
        if (taskId.isBlank()) return
        val appCtx = context.applicationContext
        val prefix = "$taskId::"
        val matches: (String) -> Boolean = { id -> id == taskId || id.startsWith(prefix) }
        val ringing = _activeRingingAlarm.value
        if (ringing != null && matches(ringing.alarmId)) {
            AlarmSoundPlayer.stop()
            _activeRingingAlarm.value = null
        }
        val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        synchronized(syncLock) {
            for (existing in AlarmStoragePrefs.readAllAlarms(appCtx)) {
                if (matches(existing.id)) {
                    AlarmStoragePrefs.cancelSystemAlarm(appCtx, existing.id)
                    AlarmStoragePrefs.removeAlarm(appCtx, existing.id)
                    nm.cancel(existing.id.hashCode())
                }
            }
        }
        if (ringing != null && matches(ringing.alarmId)) {
            nm.cancel(ringing.alarmId.hashCode())
        }
    }

    @Volatile
    var onTasksMutatedCallback: ((Context) -> Unit)? = null

    @Volatile
    var onAlarmActionSyncCallback: (suspend (Context) -> Unit)? = null

    fun scheduledCount(context: Context): Int = AlarmStoragePrefs.readAllAlarms(context).size

    fun canScheduleExactAlarms(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return true
        val am = context.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        return am.canScheduleExactAlarms()
    }

    fun canUseFullScreenIntent(context: Context): Boolean {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE) return true
        val nm = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        return nm.canUseFullScreenIntent()
    }

    fun syncFromRust(context: Context, horizonHours: UInt = AlarmReliabilityHelper.DEFAULT_HORIZON_HOURS) {
        synchronized(syncLock) {
            val appCtx = context.applicationContext
            AlarmReliabilityHelper.scheduleResyncHeartbeat(appCtx)
            val upcoming = runCatching {
                NotoCoreRuntime.tasksEngine(appCtx).computeUpcomingAlarms(horizonHours)
            }.onFailure { err ->
                Log.e(TAG, "computeUpcomingAlarms failed", err)
            }.getOrElse { return }

            val now = System.currentTimeMillis()
            val ringingId = _activeRingingAlarm.value?.alarmId
            val eligible = upcoming.mapNotNull { item ->
                val triggerAt = computeTriggerTimestamp(item.triggerAtMs, now) ?: return@mapNotNull null
                item to triggerAt
            }
            val nextIds = eligible.mapTo(HashSet()) { it.first.alarmId }
            val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
            for (existing in AlarmStoragePrefs.readAllAlarms(appCtx)) {
                if (existing.id !in nextIds) {
                    AlarmStoragePrefs.cancelSystemAlarm(appCtx, existing.id)
                    AlarmStoragePrefs.removeAlarm(appCtx, existing.id)
                    nm.cancel(existing.id.hashCode())
                    if (existing.id == ringingId) {
                        AlarmSoundPlayer.stop()
                        clearRingingAlarm(existing.id)
                    }
                }
            }
            if (ringingId != null && ringingId !in nextIds) {
                AlarmSoundPlayer.stop()
                clearRingingAlarm(ringingId)
                nm.cancel(ringingId.hashCode())
            }
            for ((item, triggerAt) in eligible) {
                if (item.alarmId == ringingId) continue
                val entry = PersistedAlarmEntry(
                    id = item.alarmId,
                    timestamp = triggerAt,
                    title = item.title,
                    isAlarm = item.isAlarm,
                    ringtoneUri = item.ringtoneUri,
                    snoozeMinutes = item.snoozeMinutes.coerceAtLeast(1),
                )
                AlarmStoragePrefs.saveAlarm(appCtx, entry)
                AlarmStoragePrefs.scheduleSystemAlarm(appCtx, entry)
            }
        }
    }

    internal fun computeTriggerTimestamp(requestedMs: Long, nowMs: Long): Long? {
        if (requestedMs <= nowMs - 10_000L) return null
        return if (requestedMs > nowMs) requestedMs else nowMs + 2_000L
    }

    private const val KEY_DEFAULT_ALARM = "default_alarm_enabled"
    private const val KEY_DEFAULT_SNOOZE = "default_snooze_minutes"
    private const val KEY_DEFAULT_RINGTONE_URI = "default_ringtone_uri"
    private const val KEY_DEFAULT_RINGTONE_TITLE = "default_ringtone_title"

    private fun alarmPrefs(context: Context) =
        context.applicationContext.getSharedPreferences(AlarmStoragePrefs.PREFS_NAME, Context.MODE_PRIVATE)

    fun readDefaultAlarmEnabled(context: Context): Boolean = alarmPrefs(context).getBoolean(KEY_DEFAULT_ALARM, false)

    fun saveDefaultAlarmEnabled(context: Context, enabled: Boolean) {
        alarmPrefs(context).edit().putBoolean(KEY_DEFAULT_ALARM, enabled).apply()
    }

    fun readDefaultSnoozeMinutes(context: Context): Int =
        alarmPrefs(context).getInt(KEY_DEFAULT_SNOOZE, AlarmStoragePrefs.DEFAULT_SNOOZE_MINUTES).coerceIn(1, 60)

    fun saveDefaultSnoozeMinutes(context: Context, minutes: Int) {
        alarmPrefs(context).edit().putInt(KEY_DEFAULT_SNOOZE, minutes.coerceIn(1, 60)).apply()
    }

    fun readDefaultRingtoneUri(context: Context): String? =
        alarmPrefs(context).getString(KEY_DEFAULT_RINGTONE_URI, null)?.ifBlank { null }

    fun readDefaultRingtoneTitle(context: Context): String? =
        alarmPrefs(context).getString(KEY_DEFAULT_RINGTONE_TITLE, null)?.ifBlank { null }

    fun saveDefaultRingtone(context: Context, uri: String?, title: String?) {
        alarmPrefs(context).edit()
            .putString(KEY_DEFAULT_RINGTONE_URI, uri.orEmpty())
            .putString(KEY_DEFAULT_RINGTONE_TITLE, title.orEmpty())
            .apply()
    }

    fun listAlarmRingtones(context: Context): List<Pair<String, String>> {
        val out = ArrayList<Pair<String, String>>()
        runCatching {
            val mgr = RingtoneManager(context.applicationContext).apply {
                setType(RingtoneManager.TYPE_ALARM or RingtoneManager.TYPE_RINGTONE)
            }
            mgr.cursor?.use { cursor ->
                while (cursor.moveToNext() && out.size < 40) {
                    val title = cursor.getString(RingtoneManager.TITLE_COLUMN_INDEX).orEmpty().trim()
                    val uri = mgr.getRingtoneUri(cursor.position)?.toString().orEmpty()
                    if (title.isNotBlank() && uri.isNotBlank()) out.add(title to uri)
                }
            }
        }.onFailure { Log.w(TAG, "Failed listing system ringtones", it) }
        return out
    }

    fun previewRingtone(context: Context, uri: String?) = AlarmSoundPlayer.preview(context, uri)

    fun stopPreview() = AlarmSoundPlayer.stop()

    fun triggerTestAlarm(context: Context, title: String) {
        val intent = Intent(context.applicationContext, AlarmActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            putExtra("ALARM_ID", "test_alarm_preview")
            putExtra("ALARM_TITLE", title)
            putExtra("RINGTONE_URI", readDefaultRingtoneUri(context))
            putExtra("SNOOZE_MINUTES", readDefaultSnoozeMinutes(context))
        }
        context.startActivity(intent)
    }
}
