package com.notoplus.feature.widget

import android.appwidget.AppWidgetManager
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.res.Configuration
import android.util.Log
import com.notoplus.core.rust.AppThemeMode
import com.notoplus.core.rust.NotoCoreRuntime
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode
import uniffi.notoplus_mobile_ffi.TaskRowDto
import java.util.Calendar
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong

enum class WidgetLayoutStyle(val wire: String) {
    COMPACT("compact"),
    TODAY_SCHEDULE("today_schedule"),
    NEXT_TASK("next_task"),
    STANDARD_LIST("standard_list"),
    WEEK_AGENDA("week_agenda"),
    MONTH_SPLIT("month_split"),
    MONTH_GRID("month_grid"),
    COMPLETED_CHART("completed_chart");

    companion object {
        fun fromWire(raw: String?): WidgetLayoutStyle =
            entries.firstOrNull { it.wire.equals(raw?.trim(), ignoreCase = true) } ?: WEEK_AGENDA
    }
}

enum class WidgetCardStyle(val wire: String) {
    DEFAULT("default"),
    RULED("ruled"),
    PAPER_GRID("paper_grid"),
    COLOR_BANDS("color_bands");

    companion object {
        fun fromWire(raw: String?): WidgetCardStyle =
            entries.firstOrNull { it.wire.equals(raw?.trim(), ignoreCase = true) } ?: DEFAULT
    }
}

object WidgetStatePrefs {
    const val ACTION_ITEM_CLICK = "com.notoplus.feature.widget.ACTION_ITEM_CLICK"
    const val ACTION_REFRESH = "com.notoplus.feature.widget.ACTION_REFRESH"
    const val ACTION_CYCLE_MODE = "com.notoplus.feature.widget.ACTION_CYCLE_MODE"
    const val ACTION_SELECT_DATE = "com.notoplus.feature.widget.ACTION_SELECT_DATE"
    const val ACTION_SHIFT_WEEK = "com.notoplus.feature.widget.ACTION_SHIFT_WEEK"
    const val ACTION_SHIFT_MONTH = "com.notoplus.feature.widget.ACTION_SHIFT_MONTH"
    const val ACTION_STEP_NEXT_TASK = "com.notoplus.feature.widget.ACTION_STEP_NEXT_TASK"

    const val EXTRA_KIND = "extra_kind"
    const val EXTRA_TASK_ID = "extra_task_id"
    const val EXTRA_DATE_MS = "extra_date_ms"
    const val EXTRA_WEEK_DELTA = "extra_week_delta"
    const val EXTRA_MONTH_DELTA = "extra_month_delta"
    const val EXTRA_STEP_DELTA = "extra_step_delta"

    private const val TAG = "NotoWidgetState"
    private const val PREFS_NAME = "notoplus_widget_state_v2"
    private const val K_MODE = "mode"
    private const val K_SELECTED_DATE_MS = "selected_date_ms"
    private const val K_THEME_OVERRIDE = "theme_override"
    private const val K_HIDE_COMPLETED = "hide_completed"
    private const val K_LAYOUT_STYLE = "layout_style"
    private const val K_CARD_STYLE = "card_style"
    private const val K_SHOW_LUNAR = "show_lunar"
    private const val K_NEXT_TASK_INDEX = "next_task_index"

    // Lock-free in-memory mirrors prevent stale SharedPreferences reads during rapid day switches.
    private val cachedSelectedDateMs = AtomicLong(Long.MIN_VALUE)
    private val cachedNextTaskIndex = AtomicInteger(Int.MIN_VALUE)

    @Volatile
    private var cachedRows: List<TaskRowDto> = emptyList()

    @OptIn(ExperimentalCoroutinesApi::class)
    private val serialDispatcher = Dispatchers.IO.limitedParallelism(1)

    private val serialScope = CoroutineScope(
        SupervisorJob() + serialDispatcher + CoroutineExceptionHandler { _, err ->
            Log.e(TAG, "Unhandled serialized widget worker error", err)
        },
    )

    internal fun enqueueSerialized(
        pending: BroadcastReceiver.PendingResult? = null,
        block: suspend () -> Unit,
    ) {
        serialScope.launch {
            try {
                runCatching { block() }.onFailure { Log.e(TAG, "Widget operation failed", it) }
            } finally {
                pending?.finish()
            }
        }
    }

    internal fun cacheRenderedRows(rows: List<TaskRowDto>) {
        cachedRows = rows
    }

    internal fun readCachedRows(): List<TaskRowDto> = cachedRows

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
        prefs(context).edit().putString(K_MODE, wire).commit()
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

    fun readLayoutStyle(context: Context): WidgetLayoutStyle =
        WidgetLayoutStyle.fromWire(prefs(context).getString(K_LAYOUT_STYLE, WidgetLayoutStyle.WEEK_AGENDA.wire))

    fun saveLayoutStyle(context: Context, style: WidgetLayoutStyle) {
        prefs(context).edit().putString(K_LAYOUT_STYLE, style.wire).commit()
    }

    fun readCardStyle(context: Context): WidgetCardStyle =
        WidgetCardStyle.fromWire(prefs(context).getString(K_CARD_STYLE, WidgetCardStyle.DEFAULT.wire))

    fun saveCardStyle(context: Context, style: WidgetCardStyle) {
        prefs(context).edit().putString(K_CARD_STYLE, style.wire).commit()
    }

    fun readShowLunar(context: Context): Boolean =
        prefs(context).getBoolean(K_SHOW_LUNAR, NotoCoreRuntime.readShowLunar(context))

    fun saveShowLunar(context: Context, show: Boolean) {
        prefs(context).edit().putBoolean(K_SHOW_LUNAR, show).commit()
    }

    fun readThemeOverride(context: Context): AppThemeMode =
        AppThemeMode.fromWire(prefs(context).getString(K_THEME_OVERRIDE, AppThemeMode.SYSTEM.wire))

    fun saveThemeOverride(context: Context, mode: AppThemeMode) {
        prefs(context).edit().putString(K_THEME_OVERRIDE, mode.wire).commit()
    }

    fun readHideCompleted(context: Context): Boolean = prefs(context).getBoolean(K_HIDE_COMPLETED, false)

    fun saveHideCompleted(context: Context, hide: Boolean) {
        prefs(context).edit().putBoolean(K_HIDE_COMPLETED, hide).commit()
    }

    fun readSelectedDateMs(context: Context): Long {
        val mem = cachedSelectedDateMs.get()
        if (mem > 0L) return mem
        val stored = prefs(context).getLong(K_SELECTED_DATE_MS, 0L)
        val resolved = if (stored > 0L) stored else System.currentTimeMillis()
        cachedSelectedDateMs.compareAndSet(Long.MIN_VALUE, resolved)
        return resolved
    }

    fun setSelectedDateMs(context: Context, epochMs: Long) {
        val target = if (epochMs > 0L) epochMs else System.currentTimeMillis()
        cachedSelectedDateMs.set(target)
        cachedNextTaskIndex.set(0)
        prefs(context).edit().putLong(K_SELECTED_DATE_MS, target).putInt(K_NEXT_TASK_INDEX, 0).commit()
    }

    fun shiftWeek(context: Context, deltaWeeks: Int) {
        val base = readSelectedDateMs(context)
        setSelectedDateMs(context, base + deltaWeeks * 7L * 86_400_000L)
    }

    fun shiftMonth(context: Context, deltaMonths: Int) {
        val cal = Calendar.getInstance().apply { timeInMillis = readSelectedDateMs(context) }
        cal.add(Calendar.MONTH, deltaMonths)
        setSelectedDateMs(context, cal.timeInMillis)
    }

    fun readNextTaskIndex(context: Context): Int {
        val mem = cachedNextTaskIndex.get()
        if (mem >= 0) return mem
        val stored = prefs(context).getInt(K_NEXT_TASK_INDEX, 0).coerceAtLeast(0)
        cachedNextTaskIndex.compareAndSet(Int.MIN_VALUE, stored)
        return stored
    }

    fun stepNextTask(context: Context, delta: Int) {
        val next = (readNextTaskIndex(context) + delta).coerceAtLeast(0)
        cachedNextTaskIndex.set(next)
        prefs(context).edit().putInt(K_NEXT_TASK_INDEX, next).commit()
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
