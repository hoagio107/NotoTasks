package com.notoplus.feature.alarm

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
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
import kotlinx.coroutines.launch
import java.util.UUID

/**
 * Wall-clock persisted Pomodoro engine backed by AlarmManager completion wakeup and PomodoroService.
 */
object PomodoroEngine {
    private const val TAG = "NotoPomodoroEngine"
    private const val PREFS_NAME = "notoplus_pomodoro_v1"
    private const val KEY_MODE = "mode"
    private const val KEY_STATUS = "status"
    private const val KEY_FOCUS_MINUTES = "focus_minutes"
    private const val KEY_TOTAL_SEC = "total_sec"
    private const val KEY_REMAINING_SEC = "remaining_sec"
    private const val KEY_END_AT_MS = "end_at_ms"
    private const val KEY_STARTED_AT_MS = "started_at_ms"
    private const val KEY_TASK_ID = "task_id"
    private const val KEY_TASK_TITLE = "task_title"
    private const val KEY_CYCLES = "completed_cycles"
    private const val KEY_SESSIONS = "focus_sessions_tsv"
    private const val MAX_SESSIONS = 200
    private const val REQ_COMPLETE_ALARM = 79_201

    @Volatile
    private var loaded = false

    private val _state = MutableStateFlow(PomodoroState())
    val state: StateFlow<PomodoroState> = _state.asStateFlow()

    private val _sessions = MutableStateFlow<List<FocusSessionRecord>>(emptyList())
    val sessions: StateFlow<List<FocusSessionRecord>> = _sessions.asStateFlow()

    private val ioScope = CoroutineScope(
        SupervisorJob() + Dispatchers.IO + CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Pomodoro IO sync error", err)
        },
    )

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    @Synchronized
    fun ensureLoaded(context: Context) {
        val appCtx = context.applicationContext
        if (!loaded) {
            val p = prefs(appCtx)
            val focusMins = p.getInt(KEY_FOCUS_MINUTES, PomodoroMode.FOCUS.defaultMinutes).coerceIn(1, 120)
            val mode = PomodoroMode.fromWire(p.getString(KEY_MODE, null))
            val status = PomodoroStatus.fromWire(p.getString(KEY_STATUS, null))
            val defSec = (if (mode == PomodoroMode.FOCUS) focusMins else mode.defaultMinutes) * 60
            val totalSec = p.getInt(KEY_TOTAL_SEC, defSec).coerceAtLeast(60)
            val remSec = p.getInt(KEY_REMAINING_SEC, totalSec).coerceIn(0, totalSec)
            val endAt = p.getLong(KEY_END_AT_MS, 0L)
            val startedAt = p.getLong(KEY_STARTED_AT_MS, 0L)
            val taskId = p.getString(KEY_TASK_ID, null)?.ifBlank { null }
            val taskTitle = p.getString(KEY_TASK_TITLE, null)?.ifBlank { null }
            val cycles = p.getInt(KEY_CYCLES, 0).coerceAtLeast(0)
            _state.value = PomodoroState(
                mode = mode,
                status = status,
                focusMinutes = focusMins,
                totalSeconds = totalSec,
                remainingSeconds = remSec,
                endAtMs = endAt,
                startedAtMs = startedAt,
                attachedTaskId = taskId,
                attachedTaskTitle = taskTitle,
                completedCycles = cycles,
            )
            val legacy = FocusSessionCodec.decode(p.getString(KEY_SESSIONS, null))
            _sessions.value = legacy
            loaded = true
            ioScope.launch { migrateAndReloadFromRust(appCtx, legacy) }
        }
        val cur = _state.value
        if (cur.status == PomodoroStatus.RUNNING && cur.endAtMs > 0L && cur.endAtMs <= System.currentTimeMillis()) {
            handleTimerFinished(appCtx, postNotification = false)
        }
    }

    fun reloadSessionsFromRust(context: Context) {
        val appCtx = context.applicationContext
        val list = runCatching {
            NotoCoreRuntime.tasksEngine(appCtx).listFocusSessions().map(FocusSessionRecord::fromFfiDto)
        }.onFailure { Log.w(TAG, "Failed loading focus sessions from Rust", it) }.getOrNull() ?: return
        _sessions.value = list.take(MAX_SESSIONS)
    }

    private fun migrateAndReloadFromRust(appCtx: Context, legacy: List<FocusSessionRecord>) {
        if (legacy.isNotEmpty()) {
            runCatching {
                val eng = NotoCoreRuntime.tasksEngine(appCtx)
                for (rec in legacy) eng.recordFocusSession(rec.toFfiDto())
                prefs(appCtx).edit().remove(KEY_SESSIONS).apply()
            }.onFailure { Log.w(TAG, "Legacy focus session migration failed", it) }
        }
        reloadSessionsFromRust(appCtx)
    }

    @Synchronized
    fun selectMode(context: Context, mode: PomodoroMode) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        cancelCompletionAlarm(appCtx)
        PomodoroService.stop(appCtx)
        val cur = _state.value
        val secs = cur.modeDurationMinutes(mode) * 60
        updateState(appCtx, cur.copy(mode = mode, status = PomodoroStatus.IDLE, totalSeconds = secs, remainingSeconds = secs, endAtMs = 0L, startedAtMs = 0L))
    }

    @Synchronized
    fun setFocusMinutes(context: Context, minutes: Int) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        val clamped = minutes.coerceIn(1, 120)
        val cur = _state.value
        val next = if (cur.mode == PomodoroMode.FOCUS && cur.status == PomodoroStatus.IDLE) {
            val secs = clamped * 60
            cur.copy(focusMinutes = clamped, totalSeconds = secs, remainingSeconds = secs)
        } else {
            cur.copy(focusMinutes = clamped)
        }
        updateState(appCtx, next)
    }

    fun clearAttachedTask(context: Context) = attachTask(context, null, null)

    @Synchronized
    fun attachTask(context: Context, taskId: String?, taskTitle: String?) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        val cur = _state.value
        val next = cur.copy(attachedTaskId = taskId?.ifBlank { null }, attachedTaskTitle = taskTitle?.ifBlank { null })
        updateState(appCtx, next)
        when (next.status) {
            PomodoroStatus.RUNNING -> PomodoroService.startOrUpdate(appCtx, next)
            PomodoroStatus.PAUSED -> PomodoroService.showPausedNotification(appCtx, next)
            PomodoroStatus.IDLE -> Unit
        }
    }

    @Synchronized
    fun startOrResume(context: Context) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        val cur = _state.value
        if (cur.status == PomodoroStatus.RUNNING) return
        val now = System.currentTimeMillis()
        val rem = cur.remainingSeconds.takeIf { it > 0 } ?: cur.totalSeconds
        val endAt = now + rem * 1000L
        val startedAt = if (cur.status == PomodoroStatus.PAUSED && cur.startedAtMs > 0L) cur.startedAtMs else now
        val next = cur.copy(status = PomodoroStatus.RUNNING, remainingSeconds = rem, endAtMs = endAt, startedAtMs = startedAt)
        updateState(appCtx, next)
        scheduleCompletionAlarm(appCtx, endAt)
        PomodoroService.startOrUpdate(appCtx, next)
    }

    @Synchronized
    fun pause(context: Context) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        val cur = _state.value
        if (cur.status != PomodoroStatus.RUNNING) return
        val rem = cur.effectiveRemainingSeconds()
        cancelCompletionAlarm(appCtx)
        val next = cur.copy(status = PomodoroStatus.PAUSED, remainingSeconds = rem, endAtMs = 0L)
        updateState(appCtx, next)
        PomodoroService.showPausedNotification(appCtx, next)
    }

    @Synchronized
    fun reset(context: Context) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        cancelCompletionAlarm(appCtx)
        PomodoroService.stop(appCtx)
        val cur = _state.value
        val secs = cur.modeDurationMinutes() * 60
        updateState(appCtx, cur.copy(status = PomodoroStatus.IDLE, totalSeconds = secs, remainingSeconds = secs, endAtMs = 0L, startedAtMs = 0L))
    }

    @Synchronized
    fun skipToNextMode(context: Context) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        cancelCompletionAlarm(appCtx)
        PomodoroService.stop(appCtx)
        val cur = _state.value
        val nextMode = nextModeAfter(cur.mode, cur.completedCycles)
        val secs = cur.modeDurationMinutes(nextMode) * 60
        updateState(appCtx, cur.copy(mode = nextMode, status = PomodoroStatus.IDLE, totalSeconds = secs, remainingSeconds = secs, endAtMs = 0L, startedAtMs = 0L))
    }

    @Synchronized
    fun handleTimerFinished(context: Context, postNotification: Boolean = true, persistInline: Boolean = false) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        cancelCompletionAlarm(appCtx)
        PomodoroService.stop(appCtx)
        val cur = _state.value
        if (cur.status != PomodoroStatus.RUNNING) return

        val now = System.currentTimeMillis()
        val finishedWasFocus = cur.mode == PomodoroMode.FOCUS
        val nextCycles = if (finishedWasFocus) cur.completedCycles + 1 else cur.completedCycles
        if (finishedWasFocus) {
            val mins = (cur.totalSeconds / 60).coerceAtLeast(1)
            val record = FocusSessionRecord(
                id = UUID.randomUUID().toString(),
                startedAtMs = cur.startedAtMs.takeIf { it > 0L } ?: (now - cur.totalSeconds * 1000L),
                endedAtMs = now,
                durationMinutes = mins,
                taskId = cur.attachedTaskId,
                taskTitle = cur.attachedTaskTitle,
            )
            _sessions.value = (listOf(record) + _sessions.value).take(MAX_SESSIONS)
            if (persistInline) {
                persistFocusSession(appCtx, record)
            } else {
                ioScope.launch { persistFocusSession(appCtx, record) }
            }
        }

        val nextMode = nextModeAfter(cur.mode, nextCycles)
        val nextSecs = cur.modeDurationMinutes(nextMode) * 60
        updateState(
            appCtx,
            cur.copy(
                mode = nextMode,
                status = PomodoroStatus.IDLE,
                totalSeconds = nextSecs,
                remainingSeconds = nextSecs,
                endAtMs = 0L,
                startedAtMs = 0L,
                completedCycles = nextCycles,
            ),
        )
        if (postNotification) {
            PomodoroService.postCompletedAlert(appCtx, finishedWasFocus, cur.attachedTaskTitle)
        }
    }

    private fun persistFocusSession(appCtx: Context, record: FocusSessionRecord) {
        runCatching {
            NotoCoreRuntime.tasksEngine(appCtx).recordFocusSession(record.toFfiDto())
            AlarmSyncCoordinator.onTasksMutatedCallback?.invoke(appCtx)
        }.onFailure { Log.e(TAG, "Failed persisting focus session to Rust", it) }
    }

    @Synchronized
    fun deleteSession(context: Context, sessionId: String) {
        val appCtx = context.applicationContext
        ensureLoaded(appCtx)
        val updated = _sessions.value.filterNot { it.id == sessionId }
        _sessions.value = updated
        ioScope.launch {
            runCatching {
                NotoCoreRuntime.tasksEngine(appCtx).deleteFocusSession(sessionId)
                AlarmSyncCoordinator.onTasksMutatedCallback?.invoke(appCtx)
            }.onFailure { Log.e(TAG, "Failed deleting focus session in Rust", it) }
        }
    }

    internal fun nextModeAfter(current: PomodoroMode, completedCycles: Int): PomodoroMode = when (current) {
        PomodoroMode.FOCUS -> if (completedCycles > 0 && completedCycles % 4 == 0) PomodoroMode.LONG_BREAK else PomodoroMode.SHORT_BREAK
        PomodoroMode.SHORT_BREAK, PomodoroMode.LONG_BREAK -> PomodoroMode.FOCUS
    }

    private fun updateState(appCtx: Context, next: PomodoroState) {
        _state.value = next
        prefs(appCtx).edit()
            .putString(KEY_MODE, next.mode.name)
            .putString(KEY_STATUS, next.status.name)
            .putInt(KEY_FOCUS_MINUTES, next.focusMinutes)
            .putInt(KEY_TOTAL_SEC, next.totalSeconds)
            .putInt(KEY_REMAINING_SEC, next.remainingSeconds)
            .putLong(KEY_END_AT_MS, next.endAtMs)
            .putLong(KEY_STARTED_AT_MS, next.startedAtMs)
            .putString(KEY_TASK_ID, next.attachedTaskId.orEmpty())
            .putString(KEY_TASK_TITLE, next.attachedTaskTitle.orEmpty())
            .putInt(KEY_CYCLES, next.completedCycles)
            .apply()
    }

    private fun scheduleCompletionAlarm(appCtx: Context, endAtMs: Long) {
        val am = appCtx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val pi = buildCompletionPi(appCtx)
        val canExact = Build.VERSION.SDK_INT < Build.VERSION_CODES.S || am.canScheduleExactAlarms()
        runCatching {
            if (canExact) {
                val showIntent = appCtx.packageManager.getLaunchIntentForPackage(appCtx.packageName)
                    ?: Intent(appCtx, AlarmActivity::class.java)
                val showPi = PendingIntent.getActivity(appCtx, REQ_COMPLETE_ALARM xor 0x33, showIntent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
                am.setAlarmClock(AlarmManager.AlarmClockInfo(endAtMs, showPi), pi)
            } else {
                am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, endAtMs, pi)
            }
        }.onFailure { Log.w(TAG, "Failed scheduling Pomodoro completion wakeup", it) }
    }

    private fun cancelCompletionAlarm(appCtx: Context) {
        val am = appCtx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        am.cancel(buildCompletionPi(appCtx))
    }

    private fun buildCompletionPi(appCtx: Context): PendingIntent {
        val intent = Intent(appCtx, PomodoroReceiver::class.java).apply { action = PomodoroService.ACTION_COMPLETE }
        return PendingIntent.getBroadcast(appCtx, REQ_COMPLETE_ALARM, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }
}
