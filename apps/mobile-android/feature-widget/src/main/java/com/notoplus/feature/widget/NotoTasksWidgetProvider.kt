package com.notoplus.feature.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.util.Log
import android.view.View
import android.widget.RemoteViews
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class NotoTasksWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val pending = goAsync()
        val appCtx = context.applicationContext
        val ids = appWidgetIds.copyOf()
        launchWidgetIo(pending) {
            AlarmReliabilityHelper.syncFromWidgetTick(appCtx)
            for (id in ids) {
                updateWidget(appCtx, appWidgetManager, id)
            }
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        val appCtx = context.applicationContext
        when (intent.action) {
            WidgetStatePrefs.ACTION_ITEM_CLICK -> {
                val kind = intent.getStringExtra(WidgetStatePrefs.EXTRA_KIND) ?: return
                val taskId = intent.getStringExtra(WidgetStatePrefs.EXTRA_TASK_ID) ?: return
                if (kind == "TOGGLE") {
                    launchWidgetIo(goAsync()) {
                        NotoCoreRuntime.tasksEngine(appCtx).toggleTask(taskId)
                        AlarmSyncCoordinator.syncFromRust(appCtx)
                        NotoCoreRuntime.notifyTasksChangedExternally()
                        WidgetStatePrefs.refreshAll(appCtx)
                    }
                } else {
                    val open = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://task/${Uri.encode(taskId)}")).apply {
                        setPackage(context.packageName)
                        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                    }
                    runCatching { context.startActivity(open) }
                        .onFailure { Log.w(TAG, "Failed to open task deep link", it) }
                }
            }
            WidgetStatePrefs.ACTION_CYCLE_MODE -> launchWidgetIo(goAsync()) {
                WidgetStatePrefs.cycleMode(appCtx)
                refreshAllWidgets(appCtx)
            }
            WidgetStatePrefs.ACTION_SELECT_DATE -> {
                val dateMs = intent.getLongExtra(WidgetStatePrefs.EXTRA_DATE_MS, 0L)
                launchWidgetIo(goAsync()) {
                    WidgetStatePrefs.setSelectedDateMs(appCtx, dateMs)
                    refreshAllWidgets(appCtx)
                }
            }
            WidgetStatePrefs.ACTION_SHIFT_WEEK -> {
                val delta = intent.getIntExtra(WidgetStatePrefs.EXTRA_WEEK_DELTA, 0)
                if (delta != 0) {
                    launchWidgetIo(goAsync()) {
                        WidgetStatePrefs.shiftWeek(appCtx, delta)
                        refreshAllWidgets(appCtx)
                    }
                }
            }
            WidgetStatePrefs.ACTION_REFRESH -> launchWidgetIo(goAsync()) {
                NotoCoreRuntime.tasksEngine(appCtx).reloadFromDisk()
                AlarmSyncCoordinator.syncFromRust(appCtx)
                WidgetStatePrefs.refreshAll(appCtx)
            }
        }
    }

    companion object {
        private const val TAG = "NotoTasksWidget"

        private val DAY_BOX_IDS = intArrayOf(R.id.widget_day_0, R.id.widget_day_1, R.id.widget_day_2, R.id.widget_day_3, R.id.widget_day_4, R.id.widget_day_5, R.id.widget_day_6)
        private val DAY_DOW_IDS = intArrayOf(R.id.widget_day_dow_0, R.id.widget_day_dow_1, R.id.widget_day_dow_2, R.id.widget_day_dow_3, R.id.widget_day_dow_4, R.id.widget_day_dow_5, R.id.widget_day_dow_6)
        private val DAY_NUM_IDS = intArrayOf(R.id.widget_day_num_0, R.id.widget_day_num_1, R.id.widget_day_num_2, R.id.widget_day_num_3, R.id.widget_day_num_4, R.id.widget_day_num_5, R.id.widget_day_num_6)
        private val DAY_LUNAR_IDS = intArrayOf(R.id.widget_day_lunar_0, R.id.widget_day_lunar_1, R.id.widget_day_lunar_2, R.id.widget_day_lunar_3, R.id.widget_day_lunar_4, R.id.widget_day_lunar_5, R.id.widget_day_lunar_6)
        private val DAY_DOT_IDS = intArrayOf(R.id.widget_day_dot_0, R.id.widget_day_dot_1, R.id.widget_day_dot_2, R.id.widget_day_dot_3, R.id.widget_day_dot_4, R.id.widget_day_dot_5, R.id.widget_day_dot_6)

        internal fun launchWidgetIo(pending: PendingResult, block: suspend () -> Unit) {
            val handler = CoroutineExceptionHandler { _, err ->
                Log.e(TAG, "Unhandled widget worker exception", err)
            }
            CoroutineScope(SupervisorJob() + Dispatchers.IO + handler).launch {
                try {
                    runCatching { block() }.onFailure { Log.e(TAG, "Widget operation failed", it) }
                } finally {
                    pending.finish()
                }
            }
        }

        fun refreshAllWidgets(context: Context) {
            val mgr = AppWidgetManager.getInstance(context)
            val ids = mgr.getAppWidgetIds(ComponentName(context, NotoTasksWidgetProvider::class.java))
            for (id in ids) {
                updateWidget(context, mgr, id)
            }
        }

        private fun updateWidget(context: Context, mgr: AppWidgetManager, widgetId: Int) {
            val views = RemoteViews(context.packageName, R.layout.widget_tasks_list)
            val isLight = WidgetStatePrefs.isLightTheme(context)
            val appLocale = NotoCoreRuntime.readLocale(context)
            val s = NotoStrings.forLocale(appLocale)
            val isEn = appLocale == AppLocale.EN
            val mode = WidgetStatePrefs.readMode(context)
            val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
            val engine = NotoCoreRuntime.tasksEngine(context)
            val dash = engine.buildWidgetDashboard(mode, selectedMs, appLocale.wire)
            val week = engine.getWeekStrip(selectedMs, appLocale.wire)

            val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
            val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
            val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
            val danger = if (isLight) Color.rgb(229, 72, 77) else Color.rgb(239, 91, 91)
            val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 42, 54)
            val onPrimary = Color.rgb(255, 255, 255)
            val showLunar = NotoCoreRuntime.readShowLunar(context)

            views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
            views.setInt(R.id.widget_header_divider, "setBackgroundColor", divider)
            views.setInt(R.id.widget_btn_voice, "setBackgroundResource", if (isLight) R.drawable.widget_fab_secondary_light else R.drawable.widget_fab_secondary_dark)
            views.setInt(R.id.widget_day_summary_count, "setBackgroundResource", if (isLight) R.drawable.widget_count_pill_light else R.drawable.widget_count_pill_dark)
            views.setInt(R.id.widget_header_count, "setBackgroundResource", if (isLight) R.drawable.widget_count_pill_light else R.drawable.widget_count_pill_dark)
            views.setTextColor(R.id.widget_header_title, primaryFg)
            views.setTextColor(R.id.widget_header_count, primaryFg)
            views.setTextColor(R.id.widget_month_label, primaryFg)
            views.setTextColor(R.id.widget_day_summary_title, primaryFg)
            views.setTextColor(R.id.widget_day_summary_count, primaryFg)
            views.setTextColor(R.id.widget_empty_title, mutedFg)
            views.setTextViewText(R.id.widget_empty_title, s.noTasksEmpty)

            val modeTitle = when (mode) {
                MobileTaskViewMode.INBOX -> s.tabInbox
                MobileTaskViewMode.OVERDUE -> s.tabOverdue
                else -> s.tabToday
            }
            val modeIcon = when (mode) {
                MobileTaskViewMode.INBOX -> R.drawable.ic_widget_inbox
                MobileTaskViewMode.OVERDUE -> R.drawable.ic_widget_alert
                else -> R.drawable.ic_widget_today
            }
            val modeTint = if (mode == MobileTaskViewMode.OVERDUE) danger else accent
            views.setTextViewText(R.id.widget_header_title, modeTitle)
            views.setImageViewResource(R.id.widget_mode_icon, modeIcon)
            views.setInt(R.id.widget_mode_icon, "setColorFilter", modeTint)
            views.setInt(R.id.widget_mode_chevron, "setColorFilter", mutedFg)
            views.setInt(R.id.widget_btn_refresh, "setColorFilter", mutedFg)
            views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)
            views.setInt(R.id.widget_btn_voice, "setColorFilter", accent)
            views.setInt(R.id.widget_btn_add, "setColorFilter", onPrimary)
            views.setInt(R.id.widget_month_icon, "setColorFilter", accent)
            views.setInt(R.id.widget_week_prev, "setColorFilter", mutedFg)
            views.setInt(R.id.widget_week_next, "setColorFilter", mutedFg)
            views.setInt(R.id.widget_day_lunar_icon, "setColorFilter", accent)
            views.setViewVisibility(R.id.widget_timeline_section, if (mode == MobileTaskViewMode.TIMELINE) View.VISIBLE else View.GONE)
            views.setViewVisibility(R.id.widget_header_count, if (mode == MobileTaskViewMode.TIMELINE) View.GONE else View.VISIBLE)
            val hideDone = WidgetStatePrefs.readHideCompleted(context)
            val visibleCount = if (hideDone) dash.items.count { !it.completed } else dash.items.size
            views.setTextViewText(R.id.widget_header_count, visibleCount.toString())

            val monthFmt = SimpleDateFormat(if (isEn) "MMMM yyyy" else "'Tháng' M, yyyy", Locale.getDefault())
            val dayFmt = SimpleDateFormat(if (isEn) "EEE, MMM d" else "EEE, dd/MM", if (isEn) Locale.US else Locale.forLanguageTag("vi-VN"))
            views.setTextViewText(R.id.widget_month_label, monthFmt.format(Date(selectedMs)))
            views.setTextViewText(R.id.widget_day_summary_title, if (mode == MobileTaskViewMode.TIMELINE) dayFmt.format(Date(selectedMs)) else modeTitle)
            views.setTextViewText(R.id.widget_day_summary_count, visibleCount.toString())
            views.setViewVisibility(R.id.widget_day_lunar_wrap, if (showLunar) View.VISIBLE else View.GONE)
            views.setTextViewText(R.id.widget_day_lunar_text, dash.lunarSelected)
            views.setTextColor(R.id.widget_day_lunar_text, accent)

            bindWeekStrip(context, views, week, isLight, primaryFg, mutedFg, accent, showLunar)
            bindWidgetActions(context, views, widgetId, mode, selectedMs)
            mgr.updateAppWidget(widgetId, views)
            @Suppress("DEPRECATION")
            mgr.notifyAppWidgetViewDataChanged(widgetId, R.id.widget_list_view)
        }

        private fun bindWeekStrip(
            context: Context,
            views: RemoteViews,
            week: List<uniffi.notoplus_mobile_ffi.WeekDayCellDto>,
            isLight: Boolean,
            primaryFg: Int,
            mutedFg: Int,
            accent: Int,
            showLunar: Boolean,
        ) {
            val onSelected = Color.rgb(255, 255, 255)
            for (i in 0 until minOf(7, week.size)) {
                val cell = week[i]
                views.setTextViewText(DAY_DOW_IDS[i], cell.weekdayLabel)
                views.setTextViewText(DAY_NUM_IDS[i], cell.solarDay.toString())
                views.setTextViewText(DAY_LUNAR_IDS[i], cell.lunarLabel)
                views.setViewVisibility(DAY_LUNAR_IDS[i], if (showLunar) View.VISIBLE else View.GONE)
                views.setViewVisibility(DAY_DOT_IDS[i], if (cell.hasTasks) View.VISIBLE else View.INVISIBLE)
                views.setInt(DAY_DOT_IDS[i], "setColorFilter", if (cell.isSelected) onSelected else accent)
                val bgRes = when {
                    cell.isSelected -> R.drawable.widget_day_selected
                    cell.isToday -> if (isLight) R.drawable.widget_day_today_light else R.drawable.widget_day_today_dark
                    else -> if (isLight) R.drawable.widget_day_idle_light else R.drawable.widget_day_idle_dark
                }
                views.setInt(DAY_BOX_IDS[i], "setBackgroundResource", bgRes)
                views.setTextColor(DAY_NUM_IDS[i], if (cell.isSelected) onSelected else primaryFg)
                views.setTextColor(DAY_DOW_IDS[i], if (cell.isSelected) onSelected else mutedFg)
                views.setTextColor(DAY_LUNAR_IDS[i], if (cell.isSelected) onSelected else mutedFg)
                views.setOnClickPendingIntent(
                    DAY_BOX_IDS[i],
                    broadcastPi(context, 700 + i, WidgetStatePrefs.ACTION_SELECT_DATE) {
                        putExtra(WidgetStatePrefs.EXTRA_DATE_MS, cell.dateMs)
                    },
                )
            }
        }

        private fun bindWidgetActions(
            context: Context,
            views: RemoteViews,
            widgetId: Int,
            mode: MobileTaskViewMode,
            selectedMs: Long,
        ) {
            views.setOnClickPendingIntent(R.id.widget_mode_switcher, broadcastPi(context, 710, WidgetStatePrefs.ACTION_CYCLE_MODE))
            views.setOnClickPendingIntent(R.id.widget_btn_refresh, broadcastPi(context, 711, WidgetStatePrefs.ACTION_REFRESH))
            views.setOnClickPendingIntent(
                R.id.widget_week_prev,
                broadcastPi(context, 712, WidgetStatePrefs.ACTION_SHIFT_WEEK) { putExtra(WidgetStatePrefs.EXTRA_WEEK_DELTA, -1) },
            )
            views.setOnClickPendingIntent(
                R.id.widget_week_next,
                broadcastPi(context, 713, WidgetStatePrefs.ACTION_SHIFT_WEEK) { putExtra(WidgetStatePrefs.EXTRA_WEEK_DELTA, 1) },
            )
            views.setOnClickPendingIntent(
                R.id.widget_month_reset,
                broadcastPi(context, 714, WidgetStatePrefs.ACTION_SELECT_DATE) { putExtra(WidgetStatePrefs.EXTRA_DATE_MS, System.currentTimeMillis()) },
            )
            val voicePi = PendingIntent.getActivity(
                context, 715,
                Intent(context, QuickVoiceActivity::class.java).apply { addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            views.setOnClickPendingIntent(R.id.widget_btn_voice, voicePi)
            val addUri = if (mode == MobileTaskViewMode.TIMELINE) "nototasks://quick-add?dateMs=$selectedMs" else "nototasks://quick-add?inbox=1"
            views.setOnClickPendingIntent(R.id.widget_btn_add, deepLinkPi(context, 716, addUri))
            views.setOnClickPendingIntent(R.id.widget_btn_settings, deepLinkPi(context, 717, "nototasks://widgets"))

            val svcIntent = Intent(context, NotoTasksWidgetService::class.java).apply {
                putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
                data = Uri.parse(toUri(Intent.URI_INTENT_SCHEME))
            }
            @Suppress("DEPRECATION")
            views.setRemoteAdapter(R.id.widget_list_view, svcIntent)
            views.setEmptyView(R.id.widget_list_view, R.id.widget_empty_view)

            val itemClickPi = PendingIntent.getBroadcast(
                context, 718,
                Intent(context, NotoTasksWidgetProvider::class.java).apply { action = WidgetStatePrefs.ACTION_ITEM_CLICK },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE,
            )
            views.setPendingIntentTemplate(R.id.widget_list_view, itemClickPi)
        }

        private fun broadcastPi(
            context: Context,
            reqCode: Int,
            actionName: String,
            extras: Intent.() -> Unit = {},
        ): PendingIntent {
            val intent = Intent(context, NotoTasksWidgetProvider::class.java).apply {
                action = actionName
                extras()
            }
            return PendingIntent.getBroadcast(
                context, reqCode, intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        }

        internal fun deepLinkPi(context: Context, reqCode: Int, uri: String): PendingIntent {
            val intent = Intent(Intent.ACTION_VIEW, Uri.parse(uri)).apply {
                setPackage(context.packageName)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            }
            return PendingIntent.getActivity(
                context, reqCode, intent,
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        }
    }
}
