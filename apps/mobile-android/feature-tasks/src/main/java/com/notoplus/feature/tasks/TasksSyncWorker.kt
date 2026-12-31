package com.notoplus.feature.tasks

import android.content.Context
import android.util.Log
import androidx.work.Constraints
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.OutOfQuotaPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.WidgetStatePrefs
import kotlinx.coroutines.withTimeoutOrNull
import java.util.concurrent.TimeUnit

class TasksSyncWorker(
    appContext: Context,
    params: WorkerParameters,
) : CoroutineWorker(appContext, params) {
    override suspend fun doWork(): Result = NotoCoreRuntime.onIo {
        val ctx = applicationContext
        runCatching {
            // Always run midnight auto-spawn, alarm horizon refresh, and widget updates even offline.
            NotoCoreRuntime.tasksEngine(ctx).reloadFromDisk()
            AlarmSyncCoordinator.syncFromRust(ctx)
            WidgetStatePrefs.refreshAll(ctx)
        }.onFailure { Log.w(TAG, "Local maintenance pass failed", it) }

        val auth = NotoCoreRuntime.authEngine(ctx)
        if (auth.getPcloudAccount() == null && auth.getGoogleAccount() == null) {
            return@onIo Result.success()
        }
        val engine = NotoCoreRuntime.tasksEngine(ctx)
        if (engine.getPendingAccountTransition() != null) {
            return@onIo Result.success()
        }
        val res = runCatching {
            val rep = engine.syncTasksNow(forceFullGtasks = false)
            NotoCoreRuntime.saveTasksLastSyncMs(ctx, rep.syncedAtMs)
            AlarmSyncCoordinator.syncFromRust(ctx)
            WidgetStatePrefs.refreshAll(ctx)
            NotoCoreRuntime.notifyTasksChangedExternally()
        }
        if (res.isSuccess) {
            Result.success()
        } else {
            Log.w(TAG, "Background TasksSyncWorker attempt=$runAttemptCount failed", res.exceptionOrNull())
            if (runAttemptCount >= MAX_RETRIES) Result.failure() else Result.retry()
        }
    }

    companion object {
        private const val TAG = "TasksSyncWorker"
        private const val PERIODIC_NAME = "nototasks_periodic_sync"
        private const val DEBOUNCED_NAME = "nototasks_debounced_sync"
        private const val MAX_RETRIES = 3
        private const val DIRECT_ALARM_SYNC_TIMEOUT_MS = 8_000L

        /**
         * Pushes an alarm action (Complete / Dismiss / Snooze) directly to Cloud inside the
         * BroadcastReceiver's `goAsync()` window so sibling desktop devices stop ringing within
         * seconds instead of waiting for Android Doze / WorkManager scheduling; falls back to
         * expedited WorkManager retry if offline or timed out.
         */
        suspend fun pushImmediatelyOrEnqueue(context: Context): Boolean {
            val ctx = context.applicationContext
            val pushed = withTimeoutOrNull(DIRECT_ALARM_SYNC_TIMEOUT_MS) {
                NotoCoreRuntime.onIo {
                    val auth = NotoCoreRuntime.authEngine(ctx)
                    if (auth.getPcloudAccount() == null && auth.getGoogleAccount() == null) {
                        return@onIo true
                    }
                    val engine = NotoCoreRuntime.tasksEngine(ctx)
                    if (engine.getPendingAccountTransition() != null) {
                        return@onIo true
                    }
                    runCatching {
                        val rep = engine.syncTasksNow(forceFullGtasks = false)
                        NotoCoreRuntime.saveTasksLastSyncMs(ctx, rep.syncedAtMs)
                        AlarmSyncCoordinator.syncFromRust(ctx)
                        WidgetStatePrefs.refreshAll(ctx)
                        NotoCoreRuntime.notifyTasksChangedExternally()
                        true
                    }.onFailure { err ->
                        Log.w(TAG, "Direct alarm sync push failed; falling back to WorkManager", err)
                    }.getOrDefault(false)
                }
            } ?: false
            if (!pushed) {
                enqueueImmediateSync(ctx)
            }
            return pushed
        }

        private val connectedConstraints = Constraints.Builder()
            .setRequiredNetworkType(NetworkType.CONNECTED)
            .build()

        fun schedulePeriodicSync(context: Context, intervalMinutes: Int = NotoCoreRuntime.readSyncIntervalMinutes(context)) {
            val wm = WorkManager.getInstance(context.applicationContext)
            if (intervalMinutes <= 0) {
                wm.cancelUniqueWork(PERIODIC_NAME)
                return
            }
            val safeMins = intervalMinutes.coerceAtLeast(15).toLong()
            val req = PeriodicWorkRequestBuilder<TasksSyncWorker>(safeMins, TimeUnit.MINUTES)
                .build()
            wm.enqueueUniquePeriodicWork(
                PERIODIC_NAME,
                ExistingPeriodicWorkPolicy.UPDATE,
                req,
            )
        }

        fun enqueueDebouncedSync(context: Context) {
            val req = OneTimeWorkRequestBuilder<TasksSyncWorker>()
                .setInitialDelay(5, TimeUnit.SECONDS)
                .setConstraints(connectedConstraints)
                .build()
            WorkManager.getInstance(context.applicationContext).enqueueUniqueWork(
                DEBOUNCED_NAME,
                ExistingWorkPolicy.REPLACE,
                req,
            )
        }

        fun enqueueImmediateSync(context: Context) {
            val req = OneTimeWorkRequestBuilder<TasksSyncWorker>()
                .setExpedited(OutOfQuotaPolicy.RUN_AS_NON_EXPEDITED_WORK_REQUEST)
                .setConstraints(connectedConstraints)
                .build()
            WorkManager.getInstance(context.applicationContext).enqueueUniqueWork(
                DEBOUNCED_NAME,
                ExistingWorkPolicy.REPLACE,
                req,
            )
        }
    }
}
