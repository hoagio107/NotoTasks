package expo.modules.notoalarm

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

class BootReceiver : BroadcastReceiver() {
  override fun onReceive(context: Context, intent: Intent) {
    val action = intent.action ?: return
    val isRescheduleTrigger =
      action == Intent.ACTION_BOOT_COMPLETED ||
        action == Intent.ACTION_MY_PACKAGE_REPLACED ||
        action == Intent.ACTION_TIME_CHANGED ||
        action == "android.intent.action.TIME_SET" ||
        action == Intent.ACTION_TIMEZONE_CHANGED

    if (!isRescheduleTrigger) return

    Log.d("NotoAlarm", "BootReceiver rescheduling persisted future alarms on action: $action")
    AlarmStoragePrefs.rescheduleFutureAlarms(context)
  }
}
