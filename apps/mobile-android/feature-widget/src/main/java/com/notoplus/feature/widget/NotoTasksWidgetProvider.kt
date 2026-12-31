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
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode
import uniffi.notoplus_mobile_ffi.TaskRowDto
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class NotoTasksWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val pending = goAsync()
        val appCtx = context.applicationContext
        val ids = appWidgetIds.copyOf()
        WidgetStatePrefs.enqueueSerialized(pending) {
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
            WidgetStatePrefs.ACTION_ITEM_CLICK -> handleItemClick(context, appCtx, intent)
            WidgetStatePrefs.ACTION_CYCLE_MODE -> WidgetStatePrefs.enqueueSerialized(goAsync()) {
                WidgetStatePrefs.cycleMode(appCtx)
                refreshAllWidgets(appCtx)
            }
            WidgetStatePrefs.ACTION_SELECT_DATE -> {
                val dateMs = intent.getLongExtra(WidgetStatePrefs.EXTRA_DATE_MS, 0L)
                WidgetStatePrefs.enqueueSerialized(goAsync()) {
                    WidgetStatePrefs.setSelectedDateMs(appCtx, dateMs)
                    refreshAllWidgets(appCtx)
                }
            }
            WidgetStatePrefs.ACTION_SHIFT_WEEK -> {
                val delta = intent.getIntExtra(WidgetStatePrefs.EXTRA_WEEK_DELTA, 0)
                if (delta != 0) {
                    WidgetStatePrefs.enqueueSerialized(goAsync()) {
                        WidgetStatePrefs.shiftWeek(appCtx, delta)
                        refreshAllWidgets(appCtx)
                    }
                }
            }
            WidgetStatePrefs.ACTION_SHIFT_MONTH -> {
                val delta = intent.getIntExtra(WidgetStatePrefs.EXTRA_MONTH_DELTA, 0)
                if (delta != 0) {
                    WidgetStatePrefs.enqueueSerialized(goAsync()) {
                        WidgetStatePrefs.shiftMonth(appCtx, delta)
                        refreshAllWidgets(appCtx)
                    }
                }
            }
            WidgetStatePrefs.ACTION_STEP_NEXT_TASK -> {
                val delta = intent.getIntExtra(WidgetStatePrefs.EXTRA_STEP_DELTA, 0)
                if (delta != 0) {
                    WidgetStatePrefs.enqueueSerialized(goAsync()) {
                        WidgetStatePrefs.stepNextTask(appCtx, delta)
                        refreshAllWidgets(appCtx)
                    }
                }
            }
            WidgetStatePrefs.ACTION_REFRESH -> WidgetStatePrefs.enqueueSerialized(goAsync()) {
                NotoCoreRuntime.tasksEngine(appCtx).reloadFromDisk()
                AlarmSyncCoordinator.syncFromRust(appCtx)
                WidgetStatePrefs.refreshAll(appCtx)
            }
        }
    }

    private fun handleItemClick(context: Context, appCtx: Context, intent: Intent) {
        val kind = intent.getStringExtra(WidgetStatePrefs.EXTRA_KIND) ?: return
        val taskId = intent.getStringExtra(WidgetStatePrefs.EXTRA_TASK_ID) ?: return
        if (kind == "TOGGLE") {
            WidgetStatePrefs.enqueueSerialized(goAsync()) {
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

    companion object {
        private const val TAG = "NotoTasksWidget"

        internal fun launchWidgetIo(pending: PendingResult, block: suspend () -> Unit) {
            WidgetStatePrefs.enqueueSerialized(pending, block)
        }

        fun refreshAllWidgets(context: Context) {
            val mgr = AppWidgetManager.getInstance(context)
            val ids = mgr.getAppWidgetIds(ComponentName(context, NotoTasksWidgetProvider::class.java))
            for (id in ids) {
                updateWidget(context, mgr, id)
            }
        }

        private fun updateWidget(context: Context, mgr: AppWidgetManager, widgetId: Int) {
            val layoutStyle = WidgetStatePrefs.readLayoutStyle(context)
            when (layoutStyle) {
                WidgetLayoutStyle.TODAY_SCHEDULE,
                WidgetLayoutStyle.NEXT_TASK,
                WidgetLayoutStyle.MONTH_SPLIT,
                WidgetLayoutStyle.MONTH_GRID,
                WidgetLayoutStyle.COMPLETED_CHART,
                -> WidgetAlternateLayouts.render(context, mgr, widgetId, layoutStyle)
                WidgetLayoutStyle.COMPACT,
                WidgetLayoutStyle.STANDARD_LIST,
                WidgetLayoutStyle.WEEK_AGENDA,
                -> renderListWidget(context, mgr, widgetId, layoutStyle)
            }
        }

        private fun renderListWidget(
            context: Context,
            mgr: AppWidgetManager,
            widgetId: Int,
            layoutStyle: WidgetLayoutStyle,
        ) {
            val views = RemoteViews(context.packageName, R.layout.widget_tasks_list)
            val isLight = WidgetStatePrefs.isLightTheme(context)
            val cardStyle = WidgetStatePrefs.readCardStyle(context)
            val appLocale = NotoCoreRuntime.readLocale(context)
            val s = NotoStrings.forLocale(appLocale)
            val isEn = appLocale == AppLocale.EN
            val mode = WidgetStatePrefs.readMode(context)
            val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
            val hideDone = WidgetStatePrefs.readHideCompleted(context)
            val showLunar = WidgetStatePrefs.readShowLunar(context)

            val engine = NotoCoreRuntime.tasksEngine(context)
            val dash = engine.buildWidgetDashboard(mode, selectedMs, appLocale.wire)
            val visibleRows: List<TaskRowDto> = if (hideDone) dash.items.filter { !it.completed } else dash.items
            val showWeek = layoutStyle == WidgetLayoutStyle.WEEK_AGENDA && mode == MobileTaskViewMode.TIMELINE

            val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
            val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
            val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
            val danger = if (isLight) Color.rgb(229, 72, 77) else Color.rgb(239, 91, 91)
            val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 42, 54)
            val onPrimary = Color.rgb(255, 255, 255)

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

            views.setViewVisibility(R.id.widget_timeline_section, if (showWeek) View.VISIBLE else View.GONE)
            views.setViewVisibility(R.id.widget_header_count, if (showWeek) View.GONE else View.VISIBLE)
            views.setTextViewText(R.id.widget_header_count, visibleRows.size.toString())

            if (showWeek) {
                val week = engine.getWeekStrip(selectedMs, appLocale.wire)
                val monthFmt = SimpleDateFormat(if (isEn) "MMMM yyyy" else "'Tháng' M, yyyy", Locale.getDefault())
                val dayFmt = SimpleDateFormat(if (isEn) "EEE, MMM d" else "EEE, dd/MM", if (isEn) Locale.US else Locale.forLanguageTag("vi-VN"))
                views.setTextViewText(R.id.widget_month_label, monthFmt.format(Date(selectedMs)))
                views.setTextViewText(R.id.widget_day_summary_title, dayFmt.format(Date(selectedMs)))
                views.setTextViewText(R.id.widget_day_summary_count, visibleRows.size.toString())
                views.setViewVisibility(R.id.widget_day_lunar_wrap, if (showLunar) View.VISIBLE else View.GONE)
                views.setTextViewText(R.id.widget_day_lunar_text, dash.lunarSelected)
                views.setTextColor(R.id.widget_day_lunar_text, accent)
                WidgetRowBuilder.bindWeekStrip(context, views, week, isLight, primaryFg, mutedFg, accent, showLunar)
            }

            bindWidgetActions(context, views, mode, selectedMs)
            WidgetRowBuilder.bindListItems(
                context = context,
                mgr = mgr,
                widgetId = widgetId,
                views = views,
                rows = visibleRows,
                isLight = isLight,
                cardStyle = cardStyle,
                compact = layoutStyle == WidgetLayoutStyle.COMPACT,
            )
        }

        private fun bindWidgetActions(
            context: Context,
            views: RemoteViews,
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
            views.setPendingIntentTemplate(R.id.widget_list_view, itemClickTemplatePi(context))
        }

        internal fun itemClickTemplatePi(context: Context): PendingIntent = PendingIntent.getBroadcast(
            context, 718,
            Intent(context, NotoTasksWidgetProvider::class.java).apply { action = WidgetStatePrefs.ACTION_ITEM_CLICK },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE,
        )

        internal fun broadcastPi(
            context: Context,
            requestCode: Int,
            actionName: String,
            extras: Intent.() -> Unit = {},
        ): PendingIntent = PendingIntent.getBroadcast(
            context, requestCode,
            Intent(context, NotoTasksWidgetProvider::class.java).apply {
                action = actionName
                extras()
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )

        internal fun deepLinkPi(context: Context, requestCode: Int, uriString: String): PendingIntent =
            PendingIntent.getActivity(
                context, requestCode,
                Intent(Intent.ACTION_VIEW, Uri.parse(uriString)).apply {
                    setPackage(context.packageName)
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
    }
}
