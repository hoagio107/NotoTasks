package expo.modules.notowidget

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import androidx.core.app.RemoteInput

class QuickNotifReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val action = intent.action ?: return
    when (action) {
      QuickNotifManager.ACTION_QUICK_ADD_REPLY -> {
        val rawText = RemoteInput.getResultsFromIntent(intent)
          ?.getCharSequence(QuickNotifManager.KEY_QUICK_TEXT)
          ?.toString()
          ?.trim()
          .orEmpty()
        if (rawText.isEmpty()) {
          QuickNotifManager.showOrUpdateNotification(context, forceShow = true)
          return
        }
        QuickNotifPrefs.enqueuePendingQuickAdd(context, rawText, System.currentTimeMillis())
        QuickNotifManager.showQuickAddConfirmation(context, rawText)
        dispatchQuickAddHeadless(context, rawText)
      }

      QuickNotifManager.ACTION_QUICK_NOTIF_DISMISSED -> {
        QuickNotifManager.hideAndScheduleResurface(context)
      }

      QuickNotifManager.ACTION_QUICK_NOTIF_RESURFACE -> {
        QuickNotifPrefs.setResurfaceAtMs(context, 0L)
        QuickNotifManager.showOrUpdateNotification(context, forceShow = true)
      }

      Intent.ACTION_BOOT_COMPLETED,
      Intent.ACTION_MY_PACKAGE_REPLACED -> {
        QuickNotifManager.resurfaceNowOrSchedulePending(context)
      }
    }
  }

  companion object {
    fun dispatchQuickAddHeadless(context: Context, text: String) {
      try {
        val svc = Intent(context, WidgetHeadlessJsTaskService::class.java).apply {
          putExtra("ACTION", "QUICK_ADD_TEXT")
          putExtra("TEXT", text)
        }
        context.startService(svc)
      } catch (_: Exception) {
        // Fallback: queued quick-add entry drains automatically on next app launch/resume.
      }
    }
  }
}
