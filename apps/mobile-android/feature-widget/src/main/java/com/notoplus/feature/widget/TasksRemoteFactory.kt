package com.notoplus.feature.widget

import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.graphics.Paint
import android.util.Log
import android.view.View
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import com.notoplus.core.rust.NotoCoreRuntime
import uniffi.notoplus_mobile_ffi.MobilePriority
import uniffi.notoplus_mobile_ffi.TaskRowDto

class NotoTasksWidgetService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = TasksRemoteFactory(applicationContext)
}

internal class TasksRemoteFactory(private val context: Context) : RemoteViewsService.RemoteViewsFactory {
    private var rows: List<TaskRowDto> = emptyList()

    override fun onCreate() = Unit
    override fun onDestroy() {
        rows = emptyList()
    }

    override fun onDataSetChanged() {
        val locale = NotoCoreRuntime.readLocale(context).wire
        val mode = WidgetStatePrefs.readMode(context)
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val hideDone = WidgetStatePrefs.readHideCompleted(context)
        rows = runCatching {
            val all = NotoCoreRuntime.tasksEngine(context).buildWidgetDashboard(mode, selectedMs, locale).items
            if (hideDone) all.filter { !it.completed } else all
        }.onFailure {
            Log.e(TAG, "Failed loading widget rows", it)
        }.getOrDefault(emptyList())
    }

    override fun getCount(): Int = rows.size

    override fun getViewAt(position: Int): RemoteViews {
        val rv = RemoteViews(context.packageName, R.layout.widget_task_row)
        val item = rows.getOrNull(position) ?: return rv
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
        val divider = if (isLight) Color.rgb(228, 231, 237) else Color.rgb(38, 43, 56)
        val overdueFg = Color.rgb(239, 68, 68)
        val isDone = item.completed || item.cancelled

        rv.setInt(R.id.widget_row_root, "setBackgroundResource", if (isLight) R.drawable.widget_row_bg_light else R.drawable.widget_row_bg_dark)
        rv.setInt(R.id.widget_row_divider, "setBackgroundColor", divider)
        rv.setTextViewText(R.id.widget_row_title, item.title)
        rv.setTextColor(R.id.widget_row_title, if (isDone) mutedFg else primaryFg)
        val titleFlags = if (isDone) Paint.ANTI_ALIAS_FLAG or Paint.STRIKE_THRU_TEXT_FLAG else Paint.ANTI_ALIAS_FLAG
        rv.setInt(R.id.widget_row_title, "setPaintFlags", titleFlags)
        rv.setViewVisibility(R.id.widget_row_checkbox_empty, if (item.completed) View.GONE else View.VISIBLE)
        rv.setViewVisibility(R.id.widget_row_checkbox_done, if (item.completed) View.VISIBLE else View.GONE)
        val boxTint = when {
            isDone -> mutedFg
            item.isOverdue -> overdueFg
            item.priority != MobilePriority.NONE -> priorityRgb(item.priority)
            else -> mutedFg
        }
        rv.setInt(R.id.widget_row_checkbox_empty, "setColorFilter", boxTint)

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

        val openFill = Intent().apply {
            putExtra(WidgetStatePrefs.EXTRA_KIND, "OPEN")
            putExtra(WidgetStatePrefs.EXTRA_TASK_ID, item.sourceTaskId)
        }
        rv.setOnClickFillInIntent(
            R.id.widget_row_check_wrap,
            Intent().apply {
                putExtra(WidgetStatePrefs.EXTRA_KIND, "TOGGLE")
                putExtra(WidgetStatePrefs.EXTRA_TASK_ID, item.id)
            },
        )
        rv.setOnClickFillInIntent(R.id.widget_row_content, openFill)
        rv.setOnClickFillInIntent(R.id.widget_row_right, openFill)
        return rv
    }

    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount(): Int = 1
    override fun getItemId(position: Int): Long = rows.getOrNull(position)?.id?.hashCode()?.toLong() ?: position.toLong()
    override fun hasStableIds(): Boolean = true

    private fun priorityRgb(priority: MobilePriority): Int = when (priority) {
        MobilePriority.URGENT -> Color.rgb(239, 68, 68)
        MobilePriority.HIGH -> Color.rgb(249, 115, 22)
        MobilePriority.MEDIUM -> Color.rgb(245, 158, 11)
        MobilePriority.LOW -> Color.rgb(59, 130, 246)
        MobilePriority.NONE -> Color.rgb(148, 163, 184)
    }

    private companion object {
        const val TAG = "NotoWidgetFactory"
    }
}
