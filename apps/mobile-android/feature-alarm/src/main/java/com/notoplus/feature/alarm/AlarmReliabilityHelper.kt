package com.notoplus.feature.alarm

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.PowerManager
import android.provider.Settings
import android.util.Log
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.IntentCompat

/**
 * Protects background alarm and reminder delivery when users primarily interact with home-screen widgets
 * and rarely launch the main Activity (Doze, App Standby, OEM battery killers, Android 11+ hibernation).
 */
object AlarmReliabilityHelper {
    const val ACTION_RESYNC_ALARMS = "com.notoplus.feature.alarm.ACTION_RESYNC_ALARMS"
    const val DEFAULT_HORIZON_HOURS: UInt = 336u // 14 days rolling schedule

    private const val TAG = "NotoAlarmReliability"
    private const val KEY_HIGH_PRIORITY_REMINDERS = "high_priority_reminders_v1"
    private const val KEY_LAST_WIDGET_RESYNC_MS = "last_widget_alarm_resync_ms"
    private const val REQ_RESYNC_HEARTBEAT = 88_109
    private const val HEARTBEAT_INTERVAL_MS = 12L * 60L * 60L * 1000L
    private const val WIDGET_RESYNC_THROTTLE_MS = 20L * 60L * 1000L

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(AlarmStoragePrefs.PREFS_NAME, Context.MODE_PRIVATE)

    fun isIgnoringBatteryOptimizations(context: Context): Boolean {
        val pm = context.applicationContext.getSystemService(Context.POWER_SERVICE) as PowerManager
        return pm.isIgnoringBatteryOptimizations(context.packageName)
    }

    fun readHighPriorityReminders(context: Context): Boolean =
        prefs(context).getBoolean(KEY_HIGH_PRIORITY_REMINDERS, true)

    fun saveHighPriorityReminders(context: Context, enabled: Boolean) {
        prefs(context).edit().putBoolean(KEY_HIGH_PRIORITY_REMINDERS, enabled).apply()
    }

    fun needsReliabilityAttention(context: Context): Boolean {
        val notifOk = NotificationManagerCompat.from(context).areNotificationsEnabled()
        val exactOk = AlarmSyncCoordinator.canScheduleExactAlarms(context)
        val batteryOk = isIgnoringBatteryOptimizations(context)
        return !notifOk || !exactOk || !batteryOk
    }

    fun scheduleResyncHeartbeat(context: Context) {
        val appCtx = context.applicationContext
        val am = appCtx.getSystemService(Context.ALARM_SERVICE) as AlarmManager
        val intent = Intent(appCtx, BootReceiver::class.java).apply { action = ACTION_RESYNC_ALARMS }
        val pi = PendingIntent.getBroadcast(
            appCtx,
            REQ_RESYNC_HEARTBEAT,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        val triggerAt = System.currentTimeMillis() + HEARTBEAT_INTERVAL_MS
        runCatching {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAt, pi)
        }.onFailure { Log.w(TAG, "Failed scheduling 12h alarm resync heartbeat", it) }
    }

    /**
     * Called from home-screen widget periodic updates so widget-only users continuously refresh the
     * 14-day AlarmManager horizon without needing to open the main app.
     */
    fun syncFromWidgetTick(context: Context) {
        val appCtx = context.applicationContext
        val now = System.currentTimeMillis()
        val last = prefs(appCtx).getLong(KEY_LAST_WIDGET_RESYNC_MS, 0L)
        if (now - last < WIDGET_RESYNC_THROTTLE_MS) return
        prefs(appCtx).edit().putLong(KEY_LAST_WIDGET_RESYNC_MS, now).apply()
        AlarmSyncCoordinator.syncFromRust(appCtx)
    }

    @SuppressLint("BatteryLife")
    fun openIgnoreBatteryOptimization(context: Context) {
        val direct = Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
            data = Uri.parse("package:${context.packageName}")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        val opened = runCatching { context.startActivity(direct) }.isSuccess
        if (!opened) {
            val fallback = Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            runCatching { context.startActivity(fallback) }
                .onFailure { openAppDetailsFallback(context) }
        }
    }

    fun openUnusedAppRestrictionsSettings(context: Context) {
        val opened = runCatching {
            val intent = IntentCompat.createManageUnusedAppRestrictionsIntent(context, context.packageName).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            context.startActivity(intent)
        }.isSuccess
        if (!opened) openAppDetailsFallback(context)
    }

    private val OEM_AUTOSTART_COMPONENTS = listOf(
        ComponentName("com.miui.securitycenter", "com.miui.permcenter.autostart.AutoStartManagementActivity"),
        ComponentName("com.coloros.safecenter", "com.coloros.safecenter.permission.startup.StartupAppListActivity"),
        ComponentName("com.oplus.safecenter", "com.oplus.safecenter.startupapp.StartupAppListActivity"),
        ComponentName("com.oppo.safe", "com.oppo.safe.permission.startup.StartupAppListActivity"),
        ComponentName("com.iqoo.secure", "com.iqoo.secure.ui.phoneoptimize.AddWhiteListActivity"),
        ComponentName("com.vivo.permissionmanager", "com.vivo.permissionmanager.activity.BgStartUpManagerActivity"),
        ComponentName("com.huawei.systemmanager", "com.huawei.systemmanager.startupmgr.ui.StartupNormalAppListActivity"),
        ComponentName("com.samsung.android.lool", "com.samsung.android.sm.battery.ui.BatteryActivity"),
        ComponentName("com.oneplus.security", "com.oneplus.security.chainlaunch.view.ChainLaunchAppListActivity"),
        ComponentName("com.asus.mobilemanager", "com.asus.mobilemanager.autostart.AutoStartActivity"),
    )

    fun openOemAutoStartSettings(context: Context) {
        val pm = context.packageManager
        for (comp in OEM_AUTOSTART_COMPONENTS) {
            val intent = Intent().setComponent(comp).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            val resolved = runCatching { pm.resolveActivity(intent, PackageManager.MATCH_DEFAULT_ONLY) }.getOrNull()
            if (resolved != null && runCatching { context.startActivity(intent) }.isSuccess) {
                return
            }
        }
        openAppDetailsFallback(context)
    }

    private fun openAppDetailsFallback(context: Context) {
        val details = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.parse("package:${context.packageName}")
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        runCatching { context.startActivity(details) }
            .onFailure { Log.w(TAG, "Failed opening app details settings", it) }
    }
}
