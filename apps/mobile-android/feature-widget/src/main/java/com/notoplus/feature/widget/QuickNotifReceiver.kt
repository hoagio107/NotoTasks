package com.notoplus.feature.widget

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import androidx.core.app.RemoteInput
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

/**
 * Handles inline RemoteInput quick-add replies, temporary hiding, and scheduled resurfacing for QuickNotifManager.
 */
class QuickNotifReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.action) {
            QuickNotifManager.ACTION_HIDE -> QuickNotifManager.hideAndScheduleResurface(context)
            QuickNotifManager.ACTION_RESURFACE -> QuickNotifManager.showOrUpdate(context, forceShow = true)
            QuickNotifManager.ACTION_REPLY -> handleInlineReply(context, intent)
        }
    }

    private fun handleInlineReply(context: Context, intent: Intent) {
        val rawText = RemoteInput.getResultsFromIntent(intent)
            ?.getCharSequence(QuickNotifManager.KEY_QUICK_TEXT)
            ?.toString()
            ?.trim()
            .orEmpty()
        if (rawText.isEmpty()) {
            QuickNotifManager.showOrUpdate(context, forceShow = true)
            return
        }
        val pending = goAsync()
        val appCtx = context.applicationContext
        val handler = CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Unhandled quick-notif inline add failure", err)
        }
        CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
            try {
                val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(appCtx))
                runCatching {
                    NotoCoreRuntime.tasksEngine(appCtx).quickCreateFromNaturalText(rawText, null)
                    AlarmSyncCoordinator.syncFromRust(appCtx)
                    NotoCoreRuntime.notifyTasksChangedExternally()
                    WidgetStatePrefs.refreshAll(appCtx)
                    AlarmSyncCoordinator.onTasksMutatedCallback?.invoke(appCtx)
                }.onSuccess {
                    QuickNotifManager.showOrUpdate(appCtx, confirmationText = "${s.quickNotifAddedPrefix}: $rawText", forceShow = true)
                }.onFailure { err ->
                    Log.e(TAG, "Quick-notif inline task creation failed", err)
                    QuickNotifManager.showOrUpdate(appCtx, confirmationText = "${s.errorPrefix}: ${err.message.orEmpty()}", forceShow = true)
                }
            } finally {
                pending.finish()
            }
        }
    }

    private companion object {
        const val TAG = "QuickNotifReceiver"
    }
}
