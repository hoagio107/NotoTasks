package com.notoplus.feature.tasks

import android.content.Context
import android.util.Log
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoToastTone
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import uniffi.notoplus_mobile_ffi.HabitRowDto
import uniffi.notoplus_mobile_ffi.HabitUpsertInputDto

/**
 * Handles serialized FFI mutations and detail loading for Habits inside [TasksViewModel].
 */
class TasksHabitsDelegate internal constructor(
    private val appCtx: Context,
    private val scope: CoroutineScope,
    private val state: MutableStateFlow<TasksUiState>,
    private val queryDelegate: TasksQueryDelegate,
) {
    private val mutex = Mutex()

    fun selectDate(dateMs: Long) {
        val normalized = TaskDateHelpers.localMidnightMs(dateMs)
        state.update { it.copy(habitDateMs = normalized) }
        refreshHabitsAndOpenDetail()
    }

    fun shiftWeek(deltaWeeks: Int) {
        val next = TaskDateHelpers.shiftLocalDaysMidnightMs(state.value.habitDateMs, deltaWeeks * 7)
        state.update { it.copy(habitDateMs = next) }
        refreshHabitsAndOpenDetail()
    }

    fun toggleShowArchived() {
        state.update { it.copy(showArchivedHabits = !it.showArchivedHabits) }
        refreshHabitsAndOpenDetail()
    }

    fun openDetail(habitId: String) {
        scope.launch {
            val dateMs = state.value.habitDateMs
            val detail = NotoCoreRuntime.onIo {
                runCatching {
                    NotoCoreRuntime.tasksEngine(appCtx).getHabitDetail(habitId, dateMs, 20)
                }.onFailure { Log.e(TAG, "openDetail failed", it) }.getOrNull()
            }
            state.update { it.copy(selectedHabitDetail = detail) }
        }
    }

    fun closeDetail() = state.update { it.copy(selectedHabitDetail = null) }

    fun openCreateEditor() = state.update {
        it.copy(habitEditorOpen = true, editingHabitRow = null)
    }

    fun openEditEditor(row: HabitRowDto) = state.update {
        it.copy(habitEditorOpen = true, editingHabitRow = row)
    }

    fun closeEditor() = state.update {
        it.copy(habitEditorOpen = false, editingHabitRow = null)
    }

    fun saveHabit(input: HabitUpsertInputDto, editingId: String?) = runHabitMutation(syncAlarms = true) {
        val eng = NotoCoreRuntime.tasksEngine(appCtx)
        if (editingId == null) {
            eng.createHabit(input)
        } else {
            eng.updateHabit(editingId, input)
        }
        state.update { it.copy(habitEditorOpen = false, editingHabitRow = null) }
    }

    fun toggleCheckin(habitId: String, dateMs: Long = state.value.habitDateMs) = runHabitMutation(syncAlarms = true) {
        NotoCoreRuntime.tasksEngine(appCtx).toggleHabitCheckin(habitId, dateMs)
    }

    fun incrementLog(habitId: String, delta: Int, dateMs: Long = state.value.habitDateMs) =
        runHabitMutation(syncAlarms = true) {
            NotoCoreRuntime.tasksEngine(appCtx).incrementHabitLog(habitId, dateMs, delta)
        }

    fun toggleSkip(habitId: String, dateMs: Long = state.value.habitDateMs) = runHabitMutation(syncAlarms = true) {
        NotoCoreRuntime.tasksEngine(appCtx).toggleHabitSkip(habitId, dateMs)
    }

    fun saveNote(habitId: String, note: String, dateMs: Long = state.value.habitDateMs) =
        runHabitMutation(syncAlarms = false) {
            NotoCoreRuntime.tasksEngine(appCtx).setHabitLogNote(habitId, dateMs, note)
        }

    fun toggleArchive(habitId: String) = runHabitMutation(syncAlarms = true) {
        NotoCoreRuntime.tasksEngine(appCtx).toggleArchiveHabit(habitId)
    }

    fun deleteHabit(habitId: String) = runHabitMutation(syncAlarms = true) {
        NotoCoreRuntime.tasksEngine(appCtx).deleteHabit(habitId)
        state.update { st ->
            if (st.selectedHabitDetail?.row?.id == habitId) st.copy(selectedHabitDetail = null) else st
        }
    }

    private fun refreshHabitsAndOpenDetail() {
        scope.launch {
            val st = state.value
            val openId = st.selectedHabitDetail?.row?.id
            val result = NotoCoreRuntime.onIo {
                runCatching {
                    val eng = NotoCoreRuntime.tasksEngine(appCtx)
                    val rows = eng.listHabitsForDate(st.habitDateMs, st.showArchivedHabits)
                    val detail = openId?.let { eng.getHabitDetail(it, st.habitDateMs, 20) }
                    rows to detail
                }.onFailure { Log.e(TAG, "refreshHabits failed", it) }.getOrNull()
            } ?: return@launch
            state.update { cur ->
                cur.copy(
                    habits = result.first,
                    selectedHabitDetail = if (cur.selectedHabitDetail?.row?.id == openId) result.second else cur.selectedHabitDetail,
                )
            }
        }
    }

    private fun runHabitMutation(syncAlarms: Boolean, block: () -> Unit) {
        scope.launch {
            mutex.withLock {
                val ok = NotoCoreRuntime.onIo {
                    runCatching {
                        block()
                        if (syncAlarms) AlarmSyncCoordinator.syncFromRust(appCtx)
                        TasksSyncWorker.enqueueDebouncedSync(appCtx)
                        true
                    }.onFailure { err ->
                        Log.e(TAG, "Habit mutation failed", err)
                        state.update { it.copy(snackbarMessage = err.message ?: "Habit error", snackbarTone = NotoToastTone.ERROR) }
                    }.getOrDefault(false)
                }
                if (ok) {
                    refreshHabitsAndOpenDetail()
                    queryDelegate.refreshAll(syncAlarms = false)
                }
            }
        }
    }

    private companion object {
        const val TAG = "TasksHabitsDelegate"
    }
}
