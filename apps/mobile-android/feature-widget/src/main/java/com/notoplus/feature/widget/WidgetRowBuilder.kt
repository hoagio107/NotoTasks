package com.notoplus.feature.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Paint
import android.net.Uri
import android.os.Build
import android.view.View
import android.widget.RemoteViews
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.TaskRowDto
import uniffi.notoplus_mobile_ffi.WeekDayCellDto

internal object WidgetRowBuilder {
    private val DAY_BOX_IDS = intArrayOf(R.id.widget_day_0, R.id.widget_day_1, R.id.widget_day_2, R.id.widget_day_3, R.id.widget_day_4, R.id.widget_day_5, R.id.widget_day_6)
    private val DAY_DOW_IDS = intArrayOf(R.id.widget_day_dow_0, R.id.widget_day_dow_1, R.id.widget_day_dow_2, R.id.widget_day_dow_3, R.id.widget_day_dow_4, R.id.widget_day_dow_5, R.id.widget_day_dow_6)
    private val DAY_NUM_IDS = intArrayOf(R.id.widget_day_num_0, R.id.widget_day_num_1, R.id.widget_day_num_2, R.id.widget_day_num_3, R.id.widget_day_num_4, R.id.widget_day_num_5, R.id.widget_day_num_6)
    private val DAY_LUNAR_IDS = intArrayOf(R.id.widget_day_lunar_0, R.id.widget_day_lunar_1, R.id.widget_day_lunar_2, R.id.widget_day_lunar_3, R.id.widget_day_lunar_4, R.id.widget_day_lunar_5, R.id.widget_day_lunar_6)
    private val DAY_DOT_IDS = intArrayOf(R.id.widget_day_dot_0, R.id.widget_day_dot_1, R.id.widget_day_dot_2, R.id.widget_day_dot_3, R.id.widget_day_dot_4, R.id.widget_day_dot_5, R.id.widget_day_dot_6)

    fun bindWeekStrip(
        context: Context,
        views: RemoteViews,
        week: List<WeekDayCellDto>,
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
                NotoTasksWidgetProvider.broadcastPi(context, 700 + i, WidgetStatePrefs.ACTION_SELECT_DATE) {
                    putExtra(WidgetStatePrefs.EXTRA_DATE_MS, cell.dateMs)
                },
            )
        }
    }
    fun bindListItems(
        context: Context,
        mgr: AppWidgetManager,
        widgetId: Int,
        views: RemoteViews,
        rows: List<TaskRowDto>,
        isLight: Boolean,
        cardStyle: WidgetCardStyle,
        compact: Boolean,
    ) {
        WidgetStatePrefs.cacheRenderedRows(rows)
        views.setEmptyView(R.id.widget_list_view, R.id.widget_empty_view)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val builder = RemoteViews.RemoteCollectionItems.Builder()
                .setHasStableIds(true)
                .setViewTypeCount(1)
            for (i in rows.indices) {
                val item = rows[i]
                val rowRv = buildRowRemoteViews(context, item, isLight, cardStyle, compact)
                builder.addItem(item.id.hashCode().toLong(), rowRv)
            }
            views.setRemoteAdapter(R.id.widget_list_view, builder.build())
            mgr.updateAppWidget(widgetId, views)
        } else {
            val svcIntent = Intent(context, NotoTasksWidgetService::class.java).apply {
                putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
                data = Uri.parse(toUri(Intent.URI_INTENT_SCHEME))
            }
            @Suppress("DEPRECATION")
            views.setRemoteAdapter(R.id.widget_list_view, svcIntent)
            mgr.updateAppWidget(widgetId, views)
            @Suppress("DEPRECATION")
            mgr.notifyAppWidgetViewDataChanged(widgetId, R.id.widget_list_view)
        }
    }

    fun buildRowRemoteViews(
        context: Context,
        item: TaskRowDto,
        isLight: Boolean,
        cardStyle: WidgetCardStyle,
        compact: Boolean,
    ): RemoteViews {
        return if (compact) {
            buildCompactRow(context, item, isLight, cardStyle)
        } else {
            buildStandardRow(context, item, isLight, cardStyle)
        }
    }

    private fun buildCompactRow(
        context: Context,
        item: TaskRowDto,
        isLight: Boolean,
        cardStyle: WidgetCardStyle,
    ): RemoteViews {
        val rv = RemoteViews(context.packageName, R.layout.widget_task_row_compact)
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 43, 56)
        val overdueFg = Color.rgb(239, 68, 68)
        val isDone = item.completed || item.cancelled

        applyRowBackground(rv, item, isLight, cardStyle, divider)
        rv.setTextViewText(R.id.widget_row_title, item.title)
        rv.setTextColor(R.id.widget_row_title, if (isDone) mutedFg else primaryFg)
        val titleFlags = if (isDone) Paint.ANTI_ALIAS_FLAG or Paint.STRIKE_THRU_TEXT_FLAG else Paint.ANTI_ALIAS_FLAG
        rv.setInt(R.id.widget_row_title, "setPaintFlags", titleFlags)
        rv.setViewVisibility(R.id.widget_row_checkbox_empty, if (item.completed) View.GONE else View.VISIBLE)
        rv.setViewVisibility(R.id.widget_row_checkbox_done, if (item.completed) View.VISIBLE else View.GONE)
        rv.setInt(R.id.widget_row_checkbox_empty, "setColorFilter", checkboxTint(item, isDone, mutedFg, overdueFg))

        rv.setViewVisibility(R.id.widget_row_time, if (item.timeLabel.isNotBlank()) View.VISIBLE else View.GONE)
        rv.setTextViewText(R.id.widget_row_time, item.timeLabel)
        rv.setTextColor(R.id.widget_row_time, if (item.isOverdue && !isDone) overdueFg else mutedFg)

        rv.setOnClickFillInIntent(R.id.widget_row_check_wrap, toggleFillIntent(item.id))
        rv.setOnClickFillInIntent(R.id.widget_row_title, openFillIntent(item.sourceTaskId))
        return rv
    }

    private fun buildStandardRow(
        context: Context,
        item: TaskRowDto,
        isLight: Boolean,
        cardStyle: WidgetCardStyle,
    ): RemoteViews {
        val rv = RemoteViews(context.packageName, R.layout.widget_task_row)
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
        val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 43, 56)
        val overdueFg = Color.rgb(239, 68, 68)
        val isDone = item.completed || item.cancelled

        applyRowBackground(rv, item, isLight, cardStyle, divider)
        rv.setTextViewText(R.id.widget_row_title, item.title)
        rv.setTextColor(R.id.widget_row_title, if (isDone) mutedFg else primaryFg)
        val titleFlags = if (isDone) Paint.ANTI_ALIAS_FLAG or Paint.STRIKE_THRU_TEXT_FLAG else Paint.ANTI_ALIAS_FLAG
        rv.setInt(R.id.widget_row_title, "setPaintFlags", titleFlags)
        rv.setViewVisibility(R.id.widget_row_checkbox_empty, if (item.completed) View.GONE else View.VISIBLE)
        rv.setViewVisibility(R.id.widget_row_checkbox_done, if (item.completed) View.VISIBLE else View.GONE)
        rv.setInt(R.id.widget_row_checkbox_empty, "setColorFilter", checkboxTint(item, isDone, mutedFg, overdueFg))

        val hasMeta = item.priority != MobilePriority.NONE || item.hasReminder || item.hasRepeat || item.subtaskSummary.isNotBlank()
        rv.setViewVisibility(R.id.widget_row_meta, if (hasMeta) View.VISIBLE else View.GONE)
        rv.setViewVisibility(R.id.widget_row_flag, if (item.priority != MobilePriority.NONE) View.VISIBLE else View.GONE)
        if (item.priority != MobilePriority.NONE) {
            rv.setInt(R.id.widget_row_flag, "setColorFilter", priorityRgb(item.priority))
        }
        rv.setViewVisibility(R.id.widget_row_reminder_icon, if (item.hasReminder) View.VISIBLE else View.GONE)
        if (item.hasReminder) {
            rv.setImageViewResource(R.id.widget_row_reminder_icon, if (item.hasAlarm) R.drawable.ic_widget_alarm else R.drawable.ic_widget_bell)
            rv.setInt(R.id.widget_row_reminder_icon, "setColorFilter", if (item.hasAlarm) Color.rgb(245, 158, 11) else accent)
        }
        rv.setViewVisibility(R.id.widget_row_repeat, if (item.hasRepeat) View.VISIBLE else View.GONE)
        if (item.hasRepeat) {
            rv.setInt(R.id.widget_row_repeat, "setColorFilter", accent)
        }
        rv.setViewVisibility(R.id.widget_row_subtitle, if (item.subtaskSummary.isNotBlank()) View.VISIBLE else View.GONE)
        rv.setTextViewText(R.id.widget_row_subtitle, item.subtaskSummary)
        rv.setTextColor(R.id.widget_row_subtitle, mutedFg)

        val hasRight = item.timeLabel.isNotBlank() || item.projectName.isNotBlank()
        rv.setViewVisibility(R.id.widget_row_right, if (hasRight) View.VISIBLE else View.GONE)
        rv.setViewVisibility(R.id.widget_row_time, if (item.timeLabel.isNotBlank()) View.VISIBLE else View.GONE)
        rv.setTextViewText(R.id.widget_row_time, item.timeLabel)
        rv.setTextColor(R.id.widget_row_time, if (item.isOverdue && !isDone) overdueFg else mutedFg)

        rv.setViewVisibility(R.id.widget_row_project_wrap, if (item.projectName.isNotBlank()) View.VISIBLE else View.GONE)
        rv.setTextViewText(R.id.widget_row_project_name, item.projectName)
        rv.setTextColor(R.id.widget_row_project_name, mutedFg)
        if (item.projectColor.isNotBlank()) {
            runCatching { Color.parseColor(item.projectColor) }.onSuccess { tint ->
                rv.setInt(R.id.widget_row_project_dot, "setColorFilter", tint)
            }
        }

        val openFill = openFillIntent(item.sourceTaskId)
        rv.setOnClickFillInIntent(R.id.widget_row_check_wrap, toggleFillIntent(item.id))
        rv.setOnClickFillInIntent(R.id.widget_row_content, openFill)
        rv.setOnClickFillInIntent(R.id.widget_row_right, openFill)
        return rv
    }

    private fun applyRowBackground(
        rv: RemoteViews,
        item: TaskRowDto,
        isLight: Boolean,
        cardStyle: WidgetCardStyle,
        divider: Int,
    ) {
        when (cardStyle) {
            WidgetCardStyle.COLOR_BANDS -> {
                val base = parseColorOrNull(item.projectColor) ?: priorityRgb(item.priority)
                val alpha = if (isLight) 36 else 44
                val tinted = Color.argb(alpha, Color.red(base), Color.green(base), Color.blue(base))
                rv.setInt(R.id.widget_row_root, "setBackgroundColor", tinted)
                rv.setViewVisibility(R.id.widget_row_divider, View.GONE)
            }
            WidgetCardStyle.RULED -> {
                rv.setInt(R.id.widget_row_root, "setBackgroundResource", if (isLight) R.drawable.widget_row_bg_light else R.drawable.widget_row_bg_dark)
                rv.setViewVisibility(R.id.widget_row_divider, View.VISIBLE)
                rv.setInt(R.id.widget_row_divider, "setBackgroundColor", divider)
            }
            WidgetCardStyle.DEFAULT, WidgetCardStyle.PAPER_GRID -> {
                rv.setInt(R.id.widget_row_root, "setBackgroundResource", if (isLight) R.drawable.widget_row_bg_light else R.drawable.widget_row_bg_dark)
                rv.setViewVisibility(R.id.widget_row_divider, View.VISIBLE)
                rv.setInt(R.id.widget_row_divider, "setBackgroundColor", divider)
            }
        }
    }

    private fun checkboxTint(item: TaskRowDto, isDone: Boolean, mutedFg: Int, overdueFg: Int): Int = when {
        isDone -> mutedFg
        item.isOverdue -> overdueFg
        item.priority != MobilePriority.NONE -> priorityRgb(item.priority)
        else -> mutedFg
    }

    private fun toggleFillIntent(taskId: String): Intent = Intent().apply {
        putExtra(WidgetStatePrefs.EXTRA_KIND, "TOGGLE")
        putExtra(WidgetStatePrefs.EXTRA_TASK_ID, taskId)
    }

    private fun openFillIntent(sourceTaskId: String): Intent = Intent().apply {
        putExtra(WidgetStatePrefs.EXTRA_KIND, "OPEN")
        putExtra(WidgetStatePrefs.EXTRA_TASK_ID, sourceTaskId)
    }

    internal fun parseColorOrNull(hex: String): Int? =
        hex.takeIf { it.isNotBlank() }?.let { runCatching { Color.parseColor(it) }.getOrNull() }

    internal fun priorityRgb(priority: MobilePriority): Int = when (priority) {
        MobilePriority.URGENT -> Color.rgb(239, 68, 68)
        MobilePriority.HIGH -> Color.rgb(249, 115, 22)
        MobilePriority.MEDIUM -> Color.rgb(245, 158, 11)
        MobilePriority.LOW -> Color.rgb(59, 130, 246)
        MobilePriority.NONE -> Color.rgb(148, 163, 184)
    }
}
