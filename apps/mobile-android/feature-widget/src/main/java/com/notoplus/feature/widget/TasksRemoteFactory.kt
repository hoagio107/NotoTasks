package com.notoplus.feature.widget

import android.content.Context
import android.content.Intent
import android.util.Log
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import com.notoplus.core.rust.NotoCoreRuntime
import uniffi.notoplus_mobile_ffi.TaskRowDto

class NotoTasksWidgetService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory = TasksRemoteFactory(applicationContext)
}

/**
 * Legacy API 26–30 fallback factory; on Android 12+ (API 31+) `WidgetRowBuilder` binds
 * `RemoteViews.RemoteCollectionItems` atomically with zero `RemoteViewsService` round-trips.
 */
internal class TasksRemoteFactory(private val context: Context) : RemoteViewsService.RemoteViewsFactory {
    private var rows: List<TaskRowDto> = emptyList()

    override fun onCreate() = Unit

    override fun onDestroy() {
        rows = emptyList()
    }

    override fun onDataSetChanged() {
        val cached = WidgetStatePrefs.readCachedRows()
        if (cached.isNotEmpty()) {
            rows = cached
            return
        }
        val locale = NotoCoreRuntime.readLocale(context).wire
        val mode = WidgetStatePrefs.readMode(context)
        val selectedMs = WidgetStatePrefs.readSelectedDateMs(context)
        val hideDone = WidgetStatePrefs.readHideCompleted(context)
        rows = runCatching {
            val all = NotoCoreRuntime.tasksEngine(context).buildWidgetDashboard(mode, selectedMs, locale).items
            if (hideDone) all.filter { !it.completed } else all
        }.onFailure {
            Log.e(TAG, "Failed loading legacy widget rows", it)
        }.getOrDefault(emptyList())
    }

    override fun getCount(): Int = rows.size

    override fun getViewAt(position: Int): RemoteViews {
        val item = rows.getOrNull(position) ?: return RemoteViews(context.packageName, R.layout.widget_task_row)
        val isLight = WidgetStatePrefs.isLightTheme(context)
        val cardStyle = WidgetStatePrefs.readCardStyle(context)
        val compact = WidgetStatePrefs.readLayoutStyle(context) in setOf(
            WidgetLayoutStyle.COMPACT,
            WidgetLayoutStyle.TODAY_SCHEDULE,
            WidgetLayoutStyle.MONTH_SPLIT,
        )
        return WidgetRowBuilder.buildRowRemoteViews(context, item, isLight, cardStyle, compact)
    }

    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount(): Int = 2
    override fun getItemId(position: Int): Long = rows.getOrNull(position)?.id?.hashCode()?.toLong() ?: position.toLong()
    override fun hasStableIds(): Boolean = true

    private companion object {
        const val TAG = "NotoWidgetFactory"
    }
}
