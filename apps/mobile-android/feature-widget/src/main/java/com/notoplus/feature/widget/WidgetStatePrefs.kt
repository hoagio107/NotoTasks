package com.notoplus.feature.widget

import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.content.res.Configuration
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode

object WidgetStatePrefs {
    const val ACTION_ITEM_CLICK = "com.notoplus.feature.widget.ACTION_ITEM_CLICK"
    const val ACTION_REFRESH = "com.notoplus.feature.widget.ACTION_REFRESH"
    const val ACTION_CYCLE_MODE = "com.notoplus.feature.widget.ACTION_CYCLE_MODE"
    const val ACTION_SELECT_DATE = "com.notoplus.feature.widget.ACTION_SELECT_DATE"
    const val ACTION_SHIFT_WEEK = "com.notoplus.feature.widget.ACTION_SHIFT_WEEK"

    const val EXTRA_KIND = "extra_kind"
    const val EXTRA_TASK_ID = "extra_task_id"
    const val EXTRA_DATE_MS = "extra_date_ms"
    const val EXTRA_WEEK_DELTA = "extra_week_delta"

    private const val PREFS_NAME = "notoplus_widget_state_v2"
    private const val K_MODE = "mode"
    private const val K_SELECTED_DATE_MS = "selected_date_ms"
    private const val K_THEME_OVERRIDE = "theme_override"
    private const val K_HIDE_COMPLETED = "hide_completed"

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    fun readMode(context: Context): MobileTaskViewMode = when (prefs(context).getString(K_MODE, "TIMELINE")) {
        "INBOX" -> MobileTaskViewMode.INBOX
        "OVERDUE" -> MobileTaskViewMode.OVERDUE
        else -> MobileTaskViewMode.TIMELINE
    }

    fun setMode(context: Context, mode: MobileTaskViewMode) {
        val wire = when (mode) {
            MobileTaskViewMode.INBOX -> "INBOX"
            MobileTaskViewMode.OVERDUE -> "OVERDUE"
            else -> "TIMELINE"
        }
        prefs(context).edit().putString(K_MODE, wire).apply()
    }

    fun cycleMode(context: Context): MobileTaskViewMode {
        val next = when (readMode(context)) {
            MobileTaskViewMode.TIMELINE -> MobileTaskViewMode.INBOX
            MobileTaskViewMode.INBOX -> MobileTaskViewMode.OVERDUE
            else -> MobileTaskViewMode.TIMELINE
        }
        setMode(context, next)
        return next
    }

    fun readThemeOverride(context: Context): AppThemeMode =
        AppThemeMode.fromWire(prefs(context).getString(K_THEME_OVERRIDE, AppThemeMode.SYSTEM.wire))

    fun saveThemeOverride(context: Context, mode: AppThemeMode) {
        prefs(context).edit().putString(K_THEME_OVERRIDE, mode.wire).apply()
    }

    fun readHideCompleted(context: Context): Boolean = prefs(context).getBoolean(K_HIDE_COMPLETED, false)

    fun saveHideCompleted(context: Context, hide: Boolean) {
        prefs(context).edit().putBoolean(K_HIDE_COMPLETED, hide).apply()
    }

    fun readSelectedDateMs(context: Context): Long {
        val stored = prefs(context).getLong(K_SELECTED_DATE_MS, 0L)
        return if (stored > 0L) stored else System.currentTimeMillis()
    }

    fun setSelectedDateMs(context: Context, epochMs: Long) {
        prefs(context).edit().putLong(K_SELECTED_DATE_MS, epochMs).apply()
    }

    fun shiftWeek(context: Context, deltaWeeks: Int) {
        val base = readSelectedDateMs(context)
        setSelectedDateMs(context, base + deltaWeeks * 7L * 86_400_000L)
    }

    fun isLightTheme(context: Context): Boolean {
        val effective = when (val override = readThemeOverride(context)) {
            AppThemeMode.SYSTEM -> NotoCoreRuntime.readThemeMode(context)
            else -> override
        }
        return when (effective) {
            AppThemeMode.LIGHT -> true
            AppThemeMode.DARK -> false
            AppThemeMode.SYSTEM -> {
                val mask = context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK
                mask != Configuration.UI_MODE_NIGHT_YES
            }
        }
    }

    fun refreshAll(context: Context) {
        NotoTasksWidgetProvider.refreshAllWidgets(context)
        NotoQuickAddWidgetProvider.refreshAllQuickWidgets(context)
    }

    fun hasAnyWidgets(context: Context): Boolean {
        val mgr = AppWidgetManager.getInstance(context)
        val tasksIds = mgr.getAppWidgetIds(ComponentName(context, NotoTasksWidgetProvider::class.java))
        val quickIds = mgr.getAppWidgetIds(ComponentName(context, NotoQuickAddWidgetProvider::class.java))
        return tasksIds.isNotEmpty() || quickIds.isNotEmpty()
    }
}
