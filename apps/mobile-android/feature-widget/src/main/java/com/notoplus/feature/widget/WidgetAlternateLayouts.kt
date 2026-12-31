package com.notoplus.feature.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.graphics.Color
import android.view.View
import android.widget.RemoteViews
import com.notoplus.core.rust.AppLocale
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import uniffi.notoplus_mobile_ffi.MobileStatsRange
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode
import uniffi.notoplus_mobile_ffi.TaskRowDto
import java.text.SimpleDateFormat
import java.util.Calendar
import java.util.Date
import java.util.Locale

internal object WidgetAlternateLayouts {
    fun render(
        context: Context,
        mgr: AppWidgetManager,
        widgetId: Int,
        layoutStyle: WidgetLayoutStyle,
    ) {
        when (layoutStyle) {
            WidgetLayoutStyle.TODAY_SCHEDULE -> renderTodaySchedule(context, mgr, widgetId)
            WidgetLayoutStyle.NEXT_TASK -> renderNextTask(context, mgr, widgetId)
            WidgetLayoutStyle.MONTH_SPLIT -> renderMonthSplit(context, mgr, widgetId)
            WidgetLayoutStyle.MONTH_GRID -> renderMonthGrid(context, mgr, widgetId)
            WidgetLayoutStyle.COMPLETED_CHART -> renderCompletedChart(context, mgr, widgetId)
            else -> Unit
        }
    }

    private fun renderTodaySchedule(context: Context, mgr: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_today_schedule)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val cardStyle = WidgetStatePrefs.readCardStyle(context)
        val locale = NotoCoreRuntime.readLocale(context)
        val s = NotoStrings.forLocale(locale)
        val isEn = locale == AppLocale.EN
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val hideDone = WidgetStatePrefs.readHideCompleted(context)
        val showLunar = WidgetStatePrefs.readShowLunar(context)

        val dash = NotoCoreRuntime.tasksEngine(context)
            .buildWidgetDashboard(MobileTaskViewMode.TIMELINE, selectedMs, locale.wire)
        val rows = if (hideDone) dash.items.filter { !it.completed } else dash.items

        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
        val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 42, 54)

        val cal = Calendar.getInstance().apply { timeInMillis = selectedMs }
        val daySubFmt = SimpleDateFormat(
            if (isEn) "EEE, MMM" else "EEE, 'Thg' M",
            if (isEn) Locale.US else Locale.forLanguageTag("vi-VN"),
        )
        views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
        views.setInt(R.id.widget_header_divider, "setBackgroundColor", divider)
        views.setTextViewText(R.id.sched_mode_label, s.tabToday)
        views.setTextColor(R.id.sched_mode_label, accent)
        views.setTextViewText(R.id.sched_day_big, String.format(Locale.US, "%02d", cal.get(Calendar.DAY_OF_MONTH)))
        views.setTextColor(R.id.sched_day_big, primaryFg)
        views.setTextViewText(R.id.sched_date_sub, daySubFmt.format(Date(selectedMs)))
        views.setTextColor(R.id.sched_date_sub, mutedFg)
        views.setViewVisibility(R.id.sched_lunar_sub, if (showLunar) View.VISIBLE else View.GONE)
        views.setTextViewText(R.id.sched_lunar_sub, dash.lunarSelected)
        views.setTextColor(R.id.sched_lunar_sub, accent)

        val countLabel = if (isEn) "${rows.size} tasks" else "${rows.size} việc"
        views.setTextViewText(R.id.widget_header_count, countLabel)
        views.setTextColor(R.id.widget_header_count, mutedFg)
        views.setTextViewText(R.id.widget_empty_title, s.noTasksEmpty)
        views.setTextColor(R.id.widget_empty_title, mutedFg)
        views.setInt(R.id.widget_btn_refresh, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_add, "setColorFilter", Color.WHITE)

        views.setOnClickPendingIntent(R.id.sched_left_col, NotoTasksWidgetProvider.deepLinkPi(context, 740, "nototasks://today"))
        views.setOnClickPendingIntent(R.id.widget_btn_add, NotoTasksWidgetProvider.deepLinkPi(context, 741, "nototasks://quick-add?dateMs=$selectedMs"))
        views.setOnClickPendingIntent(R.id.widget_btn_refresh, NotoTasksWidgetProvider.broadcastPi(context, 742, WidgetStatePrefs.ACTION_REFRESH))
        views.setOnClickPendingIntent(R.id.widget_btn_settings, NotoTasksWidgetProvider.deepLinkPi(context, 743, "nototasks://widgets"))
        views.setPendingIntentTemplate(R.id.widget_list_view, NotoTasksWidgetProvider.itemClickTemplatePi(context))

        WidgetRowBuilder.bindListItems(context, mgr, widgetId, views, rows, isLight, cardStyle, compact = true)
    }

    private fun renderNextTask(context: Context, mgr: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_next_task)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val locale = NotoCoreRuntime.readLocale(context)
        val s = NotoStrings.forLocale(locale)
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val dash = NotoCoreRuntime.tasksEngine(context)
            .buildWidgetDashboard(MobileTaskViewMode.TIMELINE, selectedMs, locale.wire)
        val active = dash.items.filter { !it.completed && !it.cancelled }
        val idx = if (active.isEmpty()) 0 else WidgetStatePrefs.readNextTaskIndex(context) % active.size
        val current = active.getOrNull(idx)

        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)

        views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
        views.setInt(R.id.next_btn_add, "setBackgroundResource", if (isLight) R.drawable.widget_btn_soft_light else R.drawable.widget_btn_soft_dark)
        views.setTextViewText(R.id.next_header_title, s.widgetNextTaskTitle)
        views.setTextColor(R.id.next_header_title, accent)
        views.setTextViewText(R.id.next_counter, if (active.isEmpty()) "0/0" else "${idx + 1}/${active.size}")
        views.setTextColor(R.id.next_counter, mutedFg)
        views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)
        views.setInt(R.id.next_btn_prev, "setColorFilter", mutedFg)
        views.setInt(R.id.next_btn_next, "setColorFilter", mutedFg)
        views.setInt(R.id.next_add_icon, "setColorFilter", accent)
        views.setInt(R.id.next_done_icon, "setColorFilter", Color.WHITE)

        views.setTextViewText(R.id.next_task_title, current?.title ?: s.noTasksEmpty)
        views.setTextColor(R.id.next_task_title, if (current != null) primaryFg else mutedFg)
        val subText = current?.let {
            listOf(it.timeLabel, it.projectName).filter { part -> part.isNotBlank() }.joinToString(" · ").ifBlank { s.tabToday }
        } ?: s.tabToday
        views.setTextViewText(R.id.next_task_sub, subText)
        views.setTextColor(R.id.next_task_sub, mutedFg)

        views.setOnClickPendingIntent(R.id.widget_btn_settings, NotoTasksWidgetProvider.deepLinkPi(context, 750, "nototasks://widgets"))
        views.setOnClickPendingIntent(
            R.id.next_btn_prev,
            NotoTasksWidgetProvider.broadcastPi(context, 751, WidgetStatePrefs.ACTION_STEP_NEXT_TASK) {
                putExtra(WidgetStatePrefs.EXTRA_STEP_DELTA, -1)
            },
        )
        views.setOnClickPendingIntent(
            R.id.next_btn_next,
            NotoTasksWidgetProvider.broadcastPi(context, 752, WidgetStatePrefs.ACTION_STEP_NEXT_TASK) {
                putExtra(WidgetStatePrefs.EXTRA_STEP_DELTA, 1)
            },
        )
        views.setOnClickPendingIntent(R.id.next_btn_add, NotoTasksWidgetProvider.deepLinkPi(context, 753, "nototasks://quick-add?dateMs=$selectedMs"))
        if (current != null) {
            views.setOnClickPendingIntent(
                R.id.next_task_body,
                NotoTasksWidgetProvider.deepLinkPi(context, 754, "nototasks://task/${current.sourceTaskId}"),
            )
            views.setOnClickPendingIntent(
                R.id.next_btn_complete,
                NotoTasksWidgetProvider.broadcastPi(context, 755, WidgetStatePrefs.ACTION_ITEM_CLICK) {
                    putExtra(WidgetStatePrefs.EXTRA_KIND, "TOGGLE")
                    putExtra(WidgetStatePrefs.EXTRA_TASK_ID, current.id)
                },
            )
        }
        mgr.updateAppWidget(widgetId, views)
    }

    private fun renderMonthSplit(context: Context, mgr: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_month_split)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val cardStyle = WidgetStatePrefs.readCardStyle(context)
        val locale = NotoCoreRuntime.readLocale(context)
        val s = NotoStrings.forLocale(locale)
        val isEn = locale == AppLocale.EN
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val hideDone = WidgetStatePrefs.readHideCompleted(context)

        val engine = NotoCoreRuntime.tasksEngine(context)
        val cells = engine.getMonthGrid(selectedMs, selectedMs, locale.wire)
        val dash = engine.buildWidgetDashboard(MobileTaskViewMode.TIMELINE, selectedMs, locale.wire)
        val rows = if (hideDone) dash.items.filter { !it.completed } else dash.items

        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 42, 54)
        val monthFmt = SimpleDateFormat(if (isEn) "MMMM yyyy" else "'Tháng' M, yyyy", Locale.getDefault())

        views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
        views.setInt(R.id.widget_header_divider, "setBackgroundColor", divider)
        views.setTextViewText(R.id.month_header_label, monthFmt.format(Date(selectedMs)))
        views.setTextColor(R.id.month_header_label, primaryFg)
        views.setTextViewText(R.id.widget_empty_title, s.noTasksEmpty)
        views.setTextColor(R.id.widget_empty_title, mutedFg)
        views.setInt(R.id.month_btn_prev, "setColorFilter", mutedFg)
        views.setInt(R.id.month_btn_next, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_add, "setColorFilter", Color.WHITE)

        WidgetMonthSplitBinder.bindInteractiveCells(context, views, cells, selectedMs, s.weekdaysShort, isLight)

        bindMonthActions(context, views, selectedMs, 760, bindBitmapOpen = false)
        views.setPendingIntentTemplate(R.id.widget_list_view, NotoTasksWidgetProvider.itemClickTemplatePi(context))
        WidgetRowBuilder.bindListItems(context, mgr, widgetId, views, rows, isLight, cardStyle, compact = true)
    }

    private fun renderMonthGrid(context: Context, mgr: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_month_grid)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val locale = NotoCoreRuntime.readLocale(context)
        val s = NotoStrings.forLocale(locale)
        val isEn = locale == AppLocale.EN
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val hideDone = WidgetStatePrefs.readHideCompleted(context)
        val showLunar = WidgetStatePrefs.readShowLunar(context)

        val engine = NotoCoreRuntime.tasksEngine(context)
        val cells = engine.getMonthGrid(selectedMs, selectedMs, locale.wire)
        val tasksByDay = HashMap<Int, List<TaskRowDto>>()
        val cal = Calendar.getInstance()
        for (cell in cells) {
            if (!cell.hasTasks) continue
            val dayItems = engine.buildWidgetDashboard(MobileTaskViewMode.TIMELINE, cell.dateMs, locale.wire).items
            val filtered = if (hideDone) dayItems.filter { !it.completed } else dayItems
            if (filtered.isNotEmpty()) {
                cal.timeInMillis = cell.dateMs
                val key = cal.get(Calendar.YEAR) * 10_000 + (cal.get(Calendar.MONTH) + 1) * 100 + cal.get(Calendar.DAY_OF_MONTH)
                tasksByDay[key] = filtered
            }
        }

        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val monthFmt = SimpleDateFormat(if (isEn) "MMMM yyyy" else "'Tháng' M, yyyy", Locale.getDefault())

        views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
        views.setTextViewText(R.id.month_header_label, monthFmt.format(Date(selectedMs)))
        views.setTextColor(R.id.month_header_label, primaryFg)
        views.setInt(R.id.month_btn_prev, "setColorFilter", mutedFg)
        views.setInt(R.id.month_btn_next, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_add, "setColorFilter", Color.WHITE)

        val bmp = WidgetCanvasRenderer.renderFullMonthGridBitmap(cells, tasksByDay, selectedMs, s.weekdaysShort, isLight, showLunar)
        views.setImageViewBitmap(R.id.month_calendar_bitmap, bmp)

        bindMonthActions(context, views, selectedMs, 770, bindBitmapOpen = true)
        mgr.updateAppWidget(widgetId, views)
    }

    private fun renderCompletedChart(context: Context, mgr: AppWidgetManager, widgetId: Int) {
        val views = RemoteViews(context.packageName, R.layout.widget_completed_chart)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val locale = NotoCoreRuntime.readLocale(context)
        val s = NotoStrings.forLocale(locale)
        val isEn = locale == AppLocale.EN
        val stats = NotoCoreRuntime.tasksEngine(context).getStatistics(MobileStatsRange.DAYS7)

        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)

        views.setInt(R.id.widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
        views.setInt(R.id.chart_total_pill, "setBackgroundResource", if (isLight) R.drawable.widget_count_pill_light else R.drawable.widget_count_pill_dark)
        views.setTextViewText(R.id.chart_header_title, s.widgetCompleted7dTitle)
        views.setTextColor(R.id.chart_header_title, primaryFg)
        views.setTextViewText(R.id.chart_total_pill, stats.completedTasks.toString())
        views.setTextColor(R.id.chart_total_pill, accent)
        views.setInt(R.id.widget_btn_refresh, "setColorFilter", mutedFg)
        views.setInt(R.id.widget_btn_settings, "setColorFilter", mutedFg)

        val bmp = WidgetCanvasRenderer.renderCompletedChartBitmap(stats, isLight, isEn)
        views.setImageViewBitmap(R.id.chart_bitmap, bmp)

        views.setOnClickPendingIntent(R.id.chart_bitmap, NotoTasksWidgetProvider.deepLinkPi(context, 780, "nototasks://stats"))
        views.setOnClickPendingIntent(R.id.widget_btn_refresh, NotoTasksWidgetProvider.broadcastPi(context, 781, WidgetStatePrefs.ACTION_REFRESH))
        views.setOnClickPendingIntent(R.id.widget_btn_settings, NotoTasksWidgetProvider.deepLinkPi(context, 782, "nototasks://widgets"))
        mgr.updateAppWidget(widgetId, views)
    }

    private fun bindMonthActions(
        context: Context,
        views: RemoteViews,
        selectedMs: Long,
        baseReq: Int,
        bindBitmapOpen: Boolean,
    ) {
        views.setOnClickPendingIntent(
            R.id.month_btn_prev,
            NotoTasksWidgetProvider.broadcastPi(context, baseReq, WidgetStatePrefs.ACTION_SHIFT_MONTH) {
                putExtra(WidgetStatePrefs.EXTRA_MONTH_DELTA, -1)
            },
        )
        views.setOnClickPendingIntent(
            R.id.month_btn_next,
            NotoTasksWidgetProvider.broadcastPi(context, baseReq + 1, WidgetStatePrefs.ACTION_SHIFT_MONTH) {
                putExtra(WidgetStatePrefs.EXTRA_MONTH_DELTA, 1)
            },
        )
        views.setOnClickPendingIntent(
            R.id.month_header_label,
            NotoTasksWidgetProvider.broadcastPi(context, baseReq + 2, WidgetStatePrefs.ACTION_SELECT_DATE) {
                putExtra(WidgetStatePrefs.EXTRA_DATE_MS, System.currentTimeMillis())
            },
        )
        if (bindBitmapOpen) {
            views.setOnClickPendingIntent(
                R.id.month_calendar_bitmap,
                NotoTasksWidgetProvider.deepLinkPi(context, baseReq + 3, "nototasks://calendar"),
            )
        }
        views.setOnClickPendingIntent(R.id.widget_btn_add, NotoTasksWidgetProvider.deepLinkPi(context, baseReq + 4, "nototasks://quick-add?dateMs=$selectedMs"))
        views.setOnClickPendingIntent(R.id.widget_btn_settings, NotoTasksWidgetProvider.deepLinkPi(context, baseReq + 5, "nototasks://widgets"))
    }
}
