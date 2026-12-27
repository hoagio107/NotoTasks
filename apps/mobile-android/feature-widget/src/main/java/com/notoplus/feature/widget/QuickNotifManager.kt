package com.notoplus.feature.widget

import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.app.RemoteInput
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings

/**
 * Manages the persistent silent Quick-Add notification bar (inline RemoteInput reply, voice shortcut, hide & auto-resurface).
 */
object QuickNotifManager {
    private const val TAG = "QuickNotifManager"
    private const val PREFS_NAME = "notoplus_quick_notif_v1"
    private const val KEY_ENABLED = "enabled"
    private const val KEY_RESURFACE_MINUTES = "resurface_minutes"
    private const val KEY_RESURFACE_AT_MS = "resurface_at_ms"

    const val CHANNEL_ID = "nototasks_quick_capture_v1"
    const val NOTIF_ID = 77_301
    const val KEY_QUICK_TEXT = "quick_notif_text"
    const val ACTION_REPLY = "com.notoplus.quicknotif.REPLY"
    const val ACTION_HIDE = "com.notoplus.quicknotif.HIDE"
    const val ACTION_RESURFACE = "com.notoplus.quicknotif.RESURFACE"

    private const val REQ_OPEN = 77_310
    private const val REQ_REPLY = 77_311
    private const val REQ_VOICE = 77_312
    private const val REQ_HIDE = 77_313
    private const val REQ_RESURFACE = 77_314

    private fun prefs(ctx: Context) =
        ctx.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun isEnabled(ctx: Context): Boolean = prefs(ctx).getBoolean(KEY_ENABLED, false)

    fun setEnabled(ctx: Context, enabled: Boolean) {
        prefs(ctx).edit().putBoolean(KEY_ENABLED, enabled).putLong(KEY_RESURFACE_AT_MS, 0L).apply()
        if (enabled) showOrUpdate(ctx, forceShow = true) else cancelAll(ctx)
    }

    fun readResurfaceMinutes(ctx: Context): Int = prefs(ctx).getInt(KEY_RESURFACE_MINUTES, 15).coerceIn(0, 60)

    fun setResurfaceMinutes(ctx: Context, minutes: Int) {
        prefs(ctx).edit().putInt(KEY_RESURFACE_MINUTES, minutes.coerceIn(0, 60)).apply()
    }

    fun resurfaceNowOrSchedulePending(ctx: Context) {
        if (!isEnabled(ctx)) return
        val resurfaceAt = prefs(ctx).getLong(KEY_RESURFACE_AT_MS, 0L)
        if (resurfaceAt == 0L || (resurfaceAt > 0L && System.currentTimeMillis() >= resurfaceAt)) {
            showOrUpdate(ctx, forceShow = true)
        }
    }

    fun showOrUpdate(ctx: Context, confirmationText: String? = null, forceShow: Boolean = false) {
        val appCtx = ctx.applicationContext
        if (!isEnabled(appCtx)) return
        if (!NotificationManagerCompat.from(appCtx).areNotificationsEnabled()) return
        val resurfaceAt = prefs(appCtx).getLong(KEY_RESURFACE_AT_MS, 0L)
        if (!forceShow && (resurfaceAt < 0L || resurfaceAt > System.currentTimeMillis())) return
        if (resurfaceAt != 0L) prefs(appCtx).edit().putLong(KEY_RESURFACE_AT_MS, 0L).apply()

        val s = NotoStrings.forLocale(NotoCoreRuntime.readLocale(appCtx))
        val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        ensureChannel(nm, s)

        val openIntent = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://quick-add")).apply {
            setPackage(appCtx.packageName)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        }
        val openPi = PendingIntent.getActivity(
            appCtx, REQ_OPEN, openIntent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val remoteInput = RemoteInput.Builder(KEY_QUICK_TEXT).setLabel(s.quickNotifHint).build()
        val replyIntent = Intent(appCtx, QuickNotifReceiver::class.java).apply { action = ACTION_REPLY }
        val replyPi = PendingIntent.getBroadcast(
            appCtx, REQ_REPLY, replyIntent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE,
        )
        val replyAction = NotificationCompat.Action.Builder(
            R.drawable.ic_widget_add, s.quickNotifReplyAction, replyPi,
        ).addRemoteInput(remoteInput).setAllowGeneratedReplies(false).build()

        val voiceIntent = Intent(appCtx, QuickVoiceActivity::class.java).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        val voicePi = PendingIntent.getActivity(
            appCtx, REQ_VOICE, voiceIntent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val hideIntent = Intent(appCtx, QuickNotifReceiver::class.java).apply { action = ACTION_HIDE }
        val hidePi = PendingIntent.getBroadcast(
            appCtx, REQ_HIDE, hideIntent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        val notif = NotificationCompat.Builder(appCtx, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_widget_add)
            .setContentTitle(s.quickNotifTitle)
            .setContentText(confirmationText ?: s.quickNotifHint)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setCategory(NotificationCompat.CATEGORY_SERVICE)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setContentIntent(openPi)
            .setDeleteIntent(hidePi)
            .addAction(replyAction)
            .addAction(R.drawable.ic_widget_mic, s.quickNotifVoiceAction, voicePi)
            .addAction(0, s.quickNotifHideAction, hidePi)
            .build()

        runCatching { nm.notify(NOTIF_ID, notif) }
            .onFailure { Log.w(TAG, "Failed posting Quick-Add notification", it) }
    }

    fun hideAndScheduleResurface(ctx: Context) {
        val appCtx = ctx.applicationContext
        val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.cancel(NOTIF_ID)
        val mins = readResurfaceMinutes(appCtx)
        if (mins <= 0) {
            prefs(appCtx).edit().putLong(KEY_RESURFACE_AT_MS, -1L).apply()
            return
        }
        val triggerAt = System.currentTimeMillis() + mins * 60_000L
        prefs(appCtx).edit().putLong(KEY_RESURFACE_AT_MS, triggerAt).apply()
        val am = appCtx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        runCatching {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAt, buildResurfacePi(appCtx))
        }.onFailure { Log.w(TAG, "Failed scheduling quick-notif resurface", it) }
    }

    fun cancelAll(ctx: Context) {
        val appCtx = ctx.applicationContext
        val nm = appCtx.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        nm.cancel(NOTIF_ID)
        val am = appCtx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        am.cancel(buildResurfacePi(appCtx))
        prefs(appCtx).edit().putLong(KEY_RESURFACE_AT_MS, 0L).apply()
    }

    private fun buildResurfacePi(appCtx: Context): PendingIntent {
        val intent = Intent(appCtx, QuickNotifReceiver::class.java).apply { action = ACTION_RESURFACE }
        return PendingIntent.getBroadcast(
            appCtx, REQ_RESURFACE, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    private fun ensureChannel(nm: NotificationManager, s: NotoStrings) {
        if (nm.getNotificationChannel(CHANNEL_ID) != null) return
        val ch = NotificationChannel(CHANNEL_ID, s.quickNotifChannelName, NotificationManager.IMPORTANCE_LOW).apply {
            description = s.quickNotifDesc
            setSound(null, null)
            enableVibration(false)
            setShowBadge(false)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        nm.createNotificationChannel(ch)
    }
}
