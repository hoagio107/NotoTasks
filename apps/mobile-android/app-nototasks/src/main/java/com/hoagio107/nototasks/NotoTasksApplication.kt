package com.hoagio107.nototasks

import android.app.Application
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.tasks.TasksSyncWorker
import com.notoplus.feature.widget.WidgetStatePrefs

class NotoTasksApplication : Application() {
    override fun onCreate() {
        super.onCreate()
        AlarmSyncCoordinator.onTasksMutatedCallback = { ctx ->
            WidgetStatePrefs.refreshAll(ctx)
            TasksSyncWorker.enqueueImmediateSync(ctx)
        }
        AlarmSyncCoordinator.onAlarmActionSyncCallback = { ctx ->
            WidgetStatePrefs.refreshAll(ctx)
            TasksSyncWorker.pushImmediatelyOrEnqueue(ctx)
        }
        TasksSyncWorker.schedulePeriodicSync(this)
    }
}
