package expo.modules.notowidget

import android.Manifest
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.RemoteInput
import androidx.core.content.ContextCompat

internal object QuickNotifManager {
  const val CHANNEL_ID = "nototasks_quick_capture"
  const val NOTIFICATION_ID = 41077
  const val KEY_QUICK_TEXT = "extra_quick_text"

  const val ACTION_QUICK_ADD_REPLY = "expo.modules.notowidget.ACTION_QUICK_ADD_REPLY"
  const val ACTION_QUICK_NOTIF_DISMISSED = "expo.modules.notowidget.ACTION_QUICK_NOTIF_DISMISSED"
  const val ACTION_QUICK_NOTIF_RESURFACE = "expo.modules.notowidget.ACTION_QUICK_NOTIF_RESURFACE"

  private const val REQ_BODY_ADD = 4101
  private const val REQ_REMOTE_INPUT = 4102
  private const val REQ_MIC_ACTIVITY = 4103
  private const val REQ_DISMISS = 4104
  private const val REQ_RESURFACE_ALARM = 4105

  fun ensureChannel(context: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.O) return
    val mgr = context.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
    if (mgr.getNotificationChannel(CHANNEL_ID) != null) return

    val state = NotoWidgetPrefs.readDashboardState(context)
    val isEn = state.locale == "en"
    val channel = NotificationChannel(
      CHANNEL_ID,
      if (isEn) "Quick Add Bar" else "Thanh tạo việc nhanh",
      NotificationManager.IMPORTANCE_LOW
    ).apply {
      description = if (isEn) {
        "Silent quick-add notification bar for typing or speaking tasks."
      } else {
        "Thanh thông báo im lặng để gõ hoặc nói tạo công việc nhanh."
      }
      setShowBadge(false)
      enableVibration(false)
      setSound(null, null)
    }
    mgr.createNotificationChannel(channel)
  }

  private fun canPostNotifications(context: Context): Boolean {
    if (!NotificationManagerCompat.from(context).areNotificationsEnabled()) return false
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      return ContextCompat.checkSelfPermission(
        context,
        Manifest.permission.POST_NOTIFICATIONS
      ) == PackageManager.PERMISSION_GRANTED
    }
    return true
  }

  fun showOrUpdateNotification(context: Context, forceShow: Boolean = false) {
    val cfg = QuickNotifPrefs.readConfig(context)
    if (!cfg.isEnabled) {
      cancelAll(context)
      return
    }
    if (!canPostNotifications(context)) return

    val now = System.currentTimeMillis()
    if (!forceShow && cfg.resurfaceAtMs > now) {
      return
    }
    if (cfg.resurfaceAtMs != 0L) {
      QuickNotifPrefs.setResurfaceAtMs(context, 0L)
    }

    ensureChannel(context)
    val notification = buildNotification(context, cfg)
    NotificationManagerCompat.from(context).notify(NOTIFICATION_ID, notification)
  }

  fun showQuickAddConfirmation(context: Context, addedText: String) {
    QuickNotifPrefs.recordConfirmation(context, addedText, System.currentTimeMillis())
    QuickNotifPrefs.setResurfaceAtMs(context, 0L)
    cancelResurfaceAlarm(context)
    showOrUpdateNotification(context, forceShow = true)
  }

  fun hideAndScheduleResurface(context: Context) {
    NotificationManagerCompat.from(context).cancel(NOTIFICATION_ID)
    val cfg = QuickNotifPrefs.readConfig(context)
    cancelResurfaceAlarm(context)
    if (!cfg.isEnabled || cfg.resurfaceMinutes <= 0) {
      QuickNotifPrefs.setResurfaceAtMs(context, 0L)
      return
    }
    val triggerAtMs = System.currentTimeMillis() + cfg.resurfaceMinutes * 60_000L
    QuickNotifPrefs.setResurfaceAtMs(context, triggerAtMs)
    scheduleResurfaceAlarm(context, triggerAtMs)
  }

  fun cancelAll(context: Context) {
    NotificationManagerCompat.from(context).cancel(NOTIFICATION_ID)
    cancelResurfaceAlarm(context)
    QuickNotifPrefs.setResurfaceAtMs(context, 0L)
  }

  fun resurfaceNowOrSchedulePending(context: Context) {
    val cfg = QuickNotifPrefs.readConfig(context)
    if (!cfg.isEnabled) return
    val now = System.currentTimeMillis()
    if (cfg.resurfaceAtMs <= 0L || cfg.resurfaceAtMs <= now) {
      showOrUpdateNotification(context, forceShow = true)
    } else {
      scheduleResurfaceAlarm(context, cfg.resurfaceAtMs)
    }
  }

  private fun scheduleResurfaceAlarm(context: Context, triggerAtMs: Long) {
    val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as? AlarmManager ?: return
    val pending = resurfacePendingIntent(context)
    try {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && !alarmManager.canScheduleExactAlarms()) {
        alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pending)
      } else {
        alarmManager.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pending)
      }
    } catch (_: SecurityException) {
      alarmManager.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMs, pending)
    }
  }

  private fun cancelResurfaceAlarm(context: Context) {
    val alarmManager = context.getSystemService(Context.ALARM_SERVICE) as? AlarmManager ?: return
    alarmManager.cancel(resurfacePendingIntent(context))
  }

  private fun resurfacePendingIntent(context: Context): PendingIntent {
    val intent = Intent(context, QuickNotifReceiver::class.java).apply {
      action = ACTION_QUICK_NOTIF_RESURFACE
    }
    return PendingIntent.getBroadcast(
      context,
      REQ_RESURFACE_ALARM,
      intent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
  }

  private fun buildNotification(context: Context, cfg: QuickNotifConfig): Notification {
    val state = NotoWidgetPrefs.readDashboardState(context)
    val isEn = state.locale == "en"
    val recentText = QuickNotifPrefs.readRecentConfirmation(context)

    val title = if (state.todayCount > 0) {
      if (isEn) "Quick Add · ${state.todayCount} today" else "Thêm nhiệm vụ · ${state.todayCount} hôm nay"
    } else {
      if (isEn) "Quick Add Task" else "Thêm nhiệm vụ"
    }

    val subtitle = when {
      recentText != null -> if (isEn) "✓ Added: $recentText" else "✓ Đã thêm: $recentText"
      state.overdueCount > 0 -> if (isEn) "${state.overdueCount} overdue · Tap, type or speak" else "${state.overdueCount} quá hạn · Gõ, nói mic hoặc chạm +"
      else -> if (isEn) "Enjoy your day! Tap, type or speak." else "Tận hưởng ngày của bạn!"
    }

    val openEditorIntent = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://add-task")).apply {
      setPackage(context.packageName)
      addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
    }
    val contentPending = PendingIntent.getActivity(
      context,
      REQ_BODY_ADD,
      openEditorIntent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )

    val dismissIntent = Intent(context, QuickNotifReceiver::class.java).apply {
      action = ACTION_QUICK_NOTIF_DISMISSED
    }
    val dismissPending = PendingIntent.getBroadcast(
      context,
      REQ_DISMISS,
      dismissIntent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )

    val remoteInput = RemoteInput.Builder(KEY_QUICK_TEXT)
      .setLabel(if (isEn) "e.g. Tomorrow 7pm team sync #work" else "VD: 19h tối mai họp nhóm #work")
      .build()
    val replyIntent = Intent(context, QuickNotifReceiver::class.java).apply {
      action = ACTION_QUICK_ADD_REPLY
    }
    val replyFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE
    } else {
      PendingIntent.FLAG_UPDATE_CURRENT
    }
    val replyPending = PendingIntent.getBroadcast(context, REQ_REMOTE_INPUT, replyIntent, replyFlags)
    val quickInputAction = NotificationCompat.Action.Builder(
      R.drawable.ic_widget_add,
      if (isEn) "+ Quick Add" else "+ Thêm nhanh",
      replyPending
    )
      .addRemoteInput(remoteInput)
      .setAllowGeneratedReplies(false)
      .build()

    val micIntent = Intent(context, QuickVoiceActivity::class.java).apply {
      addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
    }
    val micPending = PendingIntent.getActivity(
      context,
      REQ_MIC_ACTIVITY,
      micIntent,
      PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
    )
    val micAction = NotificationCompat.Action.Builder(
      R.drawable.ic_widget_mic,
      if (isEn) "Mic" else "Mic nói",
      micPending
    ).build()

    val hideLabel = when {
      cfg.resurfaceMinutes <= 0 -> if (isEn) "Hide" else "Ẩn"
      isEn -> "Hide ${cfg.resurfaceMinutes}m"
      else -> "Ẩn ${cfg.resurfaceMinutes}p"
    }
    val hideAction = NotificationCompat.Action.Builder(0, hideLabel, dismissPending).build()

    return NotificationCompat.Builder(context, CHANNEL_ID)
      .setSmallIcon(R.drawable.ic_notif_nototasks)
      .setColor(0xFF4772FA.toInt())
      .setContentTitle(title)
      .setContentText(subtitle)
      .setContentIntent(contentPending)
      .setDeleteIntent(dismissPending)
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setSilent(true)
      .setShowWhen(false)
      .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
      .setPriority(NotificationCompat.PRIORITY_LOW)
      .addAction(quickInputAction)
      .addAction(micAction)
      .addAction(hideAction)
      .build()
  }
}
