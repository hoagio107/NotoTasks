package expo.modules.notowidget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.view.View
import android.widget.RemoteViews

class NotoTasksWidgetProvider : AppWidgetProvider() {

  override fun onUpdate(
    context: Context,
    appWidgetManager: AppWidgetManager,
    appWidgetIds: IntArray
  ) {
    NotoWidgetPrefs.pruneStaleSnapshotTasksForToday(context)
    for (widgetId in appWidgetIds) {
      updateSingleWidget(context, appWidgetManager, widgetId)
    }
  }

  override fun onReceive(context: Context, intent: Intent) {
    super.onReceive(context, intent)
    when (intent.action) {
      NotoWidgetPrefs.ACTION_ITEM_CLICK -> {
        val kind = intent.getStringExtra(NotoWidgetPrefs.EXTRA_ACTION_KIND) ?: return
        val taskId = intent.getStringExtra(NotoWidgetPrefs.EXTRA_TASK_ID) ?: return
        if (kind == "TOGGLE") {
          NotoWidgetPrefs.toggleTaskInSnapshot(context, taskId)
          NotoWidgetPrefs.enqueuePendingToggle(context, taskId, System.currentTimeMillis())
          refreshAllWidgets(context)
          NotoQuickAddWidgetProvider.refreshAllQuickWidgets(context)
          try {
            val svc = Intent(context, WidgetHeadlessJsTaskService::class.java).apply {
              putExtra("ACTION", "TOGGLE_TASK")
              putExtra("TASK_ID", taskId)
            }
            context.startService(svc)
          } catch (_: Exception) {
            // Background service restriction fallback: queued toggle drains on next app launch/resume.
          }
        } else if (kind == "OPEN") {
          val openIntent = Intent(Intent.ACTION_VIEW, Uri.parse("nototasks://task/$taskId")).apply {
            setPackage(context.packageName)
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
          }
          context.startActivity(openIntent)
        }
      }
      NotoWidgetPrefs.ACTION_SWITCH_MODE -> {
        val targetMode = intent.getStringExtra(NotoWidgetPrefs.EXTRA_WIDGET_MODE) ?: return
        NotoWidgetPrefs.setActiveMode(context, targetMode)
        refreshAllWidgets(context)
      }
      NotoWidgetPrefs.ACTION_CYCLE_MODE -> {
        NotoWidgetPrefs.cycleActiveMode(context)
        refreshAllWidgets(context)
      }
      NotoWidgetPrefs.ACTION_SELECT_DATE -> {
        val dateKey = intent.getStringExtra(NotoWidgetPrefs.EXTRA_DATE_KEY) ?: ""
        NotoWidgetPrefs.setSelectedDate(context, dateKey)
        refreshAllWidgets(context)
      }
      NotoWidgetPrefs.ACTION_SHIFT_WEEK -> {
        val delta = intent.getIntExtra(NotoWidgetPrefs.EXTRA_WEEK_DELTA, 0)
        if (delta != 0) {
          NotoWidgetPrefs.shiftWeek(context, delta)
          refreshAllWidgets(context)
        }
      }
      NotoWidgetPrefs.ACTION_REFRESH_WIDGET -> {
        NotoWidgetPrefs.pruneStaleSnapshotTasksForToday(context)
        refreshAllWidgets(context)
        NotoQuickAddWidgetProvider.refreshAllQuickWidgets(context)
      }
    }
  }

  companion object {
    private val DAY_CONTAINER_IDS = intArrayOf(
      R.id.widget_day_0, R.id.widget_day_1, R.id.widget_day_2, R.id.widget_day_3,
      R.id.widget_day_4, R.id.widget_day_5, R.id.widget_day_6
    )
    private val DAY_DOW_IDS = intArrayOf(
      R.id.widget_day_dow_0, R.id.widget_day_dow_1, R.id.widget_day_dow_2, R.id.widget_day_dow_3,
      R.id.widget_day_dow_4, R.id.widget_day_dow_5, R.id.widget_day_dow_6
    )
    private val DAY_NUM_IDS = intArrayOf(
      R.id.widget_day_num_0, R.id.widget_day_num_1, R.id.widget_day_num_2, R.id.widget_day_num_3,
      R.id.widget_day_num_4, R.id.widget_day_num_5, R.id.widget_day_num_6
    )
    private val DAY_LUNAR_IDS = intArrayOf(
      R.id.widget_day_lunar_0, R.id.widget_day_lunar_1, R.id.widget_day_lunar_2, R.id.widget_day_lunar_3,
      R.id.widget_day_lunar_4, R.id.widget_day_lunar_5, R.id.widget_day_lunar_6
    )
    private val DAY_DOT_IDS = intArrayOf(
      R.id.widget_day_dot_0, R.id.widget_day_dot_1, R.id.widget_day_dot_2, R.id.widget_day_dot_3,
      R.id.widget_day_dot_4, R.id.widget_day_dot_5, R.id.widget_day_dot_6
    )

    fun refreshAllWidgets(context: Context) {
      val mgr = AppWidgetManager.getInstance(context)
      val ids = mgr.getAppWidgetIds(ComponentName(context, NotoTasksWidgetProvider::class.java))
      if (ids.isEmpty()) return

      val state = NotoWidgetPrefs.readDashboardState(context)
      val (isLightRows, parsedRows) = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        NotoWidgetPrefs.readParsedActiveRows(context)
      } else {
        Pair(state.isLight, emptyList())
      }

      for (id in ids) {
        updateSingleWidget(context, mgr, id, state, isLightRows, parsedRows)
      }
      if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
        @Suppress("DEPRECATION")
        mgr.notifyAppWidgetViewDataChanged(ids, R.id.widget_list_view)
      }
    }

    private fun deepLinkIntent(context: Context, reqCode: Int, uri: String): PendingIntent {
      val intent = Intent(Intent.ACTION_VIEW, Uri.parse(uri)).apply {
        setPackage(context.packageName)
      }
      return PendingIntent.getActivity(
        context,
        reqCode,
        intent,
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
      )
    }

    private fun broadcastIntent(
      context: Context,
      reqCode: Int,
      action: String,
      configure: (Intent) -> Unit = {}
    ): PendingIntent {
      val intent = Intent(context, NotoTasksWidgetProvider::class.java).apply {
        this.action = action
        configure(this)
      }
      return PendingIntent.getBroadcast(
        context,
        reqCode,
        intent,
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
      )
    }

    private fun bindTimelineStrip(
      context: Context,
      rv: RemoteViews,
      state: WidgetDashboardState,
      widgetId: Int,
      titleColor: Int,
      mutedColor: Int,
      primaryColor: Int,
      countPillBg: Int
    ) {
      if (state.activeMode != "timeline" || state.weekDays.isEmpty()) {
        rv.setViewVisibility(R.id.widget_timeline_section, View.GONE)
        return
      }
      rv.setViewVisibility(R.id.widget_timeline_section, View.VISIBLE)

      rv.setTextViewText(R.id.widget_month_label, state.monthLabel)
      rv.setTextColor(R.id.widget_month_label, titleColor)
      rv.setInt(R.id.widget_month_icon, "setColorFilter", primaryColor)

      val disabledColor = Color.parseColor(if (state.isLight) "#CBD5E1" else "#3F4556")
      rv.setInt(R.id.widget_week_prev, "setColorFilter", if (state.canPrevWeek) mutedColor else disabledColor)
      rv.setInt(R.id.widget_week_next, "setColorFilter", if (state.canNextWeek) mutedColor else disabledColor)

      rv.setOnClickPendingIntent(
        R.id.widget_week_prev,
        broadcastIntent(context, widgetId + 3100, NotoWidgetPrefs.ACTION_SHIFT_WEEK) {
          it.putExtra(NotoWidgetPrefs.EXTRA_WEEK_DELTA, -1)
        }
      )
      rv.setOnClickPendingIntent(
        R.id.widget_week_next,
        broadcastIntent(context, widgetId + 3101, NotoWidgetPrefs.ACTION_SHIFT_WEEK) {
          it.putExtra(NotoWidgetPrefs.EXTRA_WEEK_DELTA, 1)
        }
      )
      rv.setOnClickPendingIntent(
        R.id.widget_month_reset,
        broadcastIntent(context, widgetId + 3102, NotoWidgetPrefs.ACTION_SELECT_DATE) {
          it.putExtra(NotoWidgetPrefs.EXTRA_DATE_KEY, "")
        }
      )

      val todayBg = if (state.isLight) R.drawable.widget_day_today_light else R.drawable.widget_day_today_dark
      val idleBg = if (state.isLight) R.drawable.widget_day_idle_light else R.drawable.widget_day_idle_dark
      val lunarMuted = Color.parseColor(if (state.isLight) "#8B93A7" else "#737B8F")
      val selectedSubText = Color.parseColor("#DCE6FF")

      for (i in 0 until 7) {
        val tile = state.weekDays.getOrNull(i)
        if (tile == null) {
          rv.setViewVisibility(DAY_CONTAINER_IDS[i], View.INVISIBLE)
          continue
        }
        rv.setViewVisibility(DAY_CONTAINER_IDS[i], View.VISIBLE)

        val tileBg = when {
          tile.isSelected -> R.drawable.widget_day_selected
          tile.isToday -> todayBg
          else -> idleBg
        }
        rv.setInt(DAY_CONTAINER_IDS[i], "setBackgroundResource", tileBg)

        rv.setTextViewText(DAY_DOW_IDS[i], tile.dowLabel)
        rv.setTextColor(
          DAY_DOW_IDS[i],
          when {
            tile.isSelected -> selectedSubText
            tile.isToday -> primaryColor
            else -> mutedColor
          }
        )

        rv.setTextViewText(DAY_NUM_IDS[i], tile.dayNum)
        rv.setTextColor(
          DAY_NUM_IDS[i],
          when {
            tile.isSelected -> Color.WHITE
            tile.isToday -> primaryColor
            else -> titleColor
          }
        )

        if (state.showLunar && tile.lunarShort.isNotBlank()) {
          rv.setViewVisibility(DAY_LUNAR_IDS[i], View.VISIBLE)
          rv.setTextViewText(DAY_LUNAR_IDS[i], tile.lunarShort)
          rv.setTextColor(DAY_LUNAR_IDS[i], if (tile.isSelected) selectedSubText else lunarMuted)
        } else {
          rv.setViewVisibility(DAY_LUNAR_IDS[i], View.GONE)
        }

        if (tile.hasPending) {
          rv.setViewVisibility(DAY_DOT_IDS[i], View.VISIBLE)
          rv.setInt(DAY_DOT_IDS[i], "setColorFilter", if (tile.isSelected) Color.WHITE else primaryColor)
        } else {
          rv.setViewVisibility(DAY_DOT_IDS[i], View.INVISIBLE)
        }

        rv.setOnClickPendingIntent(
          DAY_CONTAINER_IDS[i],
          broadcastIntent(context, widgetId + 3200 + i, NotoWidgetPrefs.ACTION_SELECT_DATE) {
            it.putExtra(NotoWidgetPrefs.EXTRA_DATE_KEY, tile.dateKey)
          }
        )
      }

      rv.setTextViewText(R.id.widget_day_summary_title, state.daySummaryTitle)
      rv.setTextColor(R.id.widget_day_summary_title, titleColor)
      rv.setTextViewText(R.id.widget_day_summary_count, state.daySummaryCount.toString())
      rv.setTextColor(R.id.widget_day_summary_count, mutedColor)
      rv.setInt(R.id.widget_day_summary_count, "setBackgroundResource", countPillBg)

      if (state.showLunar && state.dayLunarFull.isNotBlank()) {
        rv.setViewVisibility(R.id.widget_day_lunar_wrap, View.VISIBLE)
        rv.setInt(R.id.widget_day_lunar_icon, "setColorFilter", primaryColor)
        rv.setTextViewText(R.id.widget_day_lunar_text, state.dayLunarFull)
        rv.setTextColor(R.id.widget_day_lunar_text, primaryColor)
      } else {
        rv.setViewVisibility(R.id.widget_day_lunar_wrap, View.GONE)
      }
    }

    internal fun updateSingleWidget(
      context: Context,
      mgr: AppWidgetManager,
      widgetId: Int,
      preloadedState: WidgetDashboardState? = null,
      preloadedLightRows: Boolean? = null,
      preloadedRows: List<WidgetListRow>? = null
    ) {
      val state = preloadedState ?: NotoWidgetPrefs.readDashboardState(context)
      val rv = RemoteViews(context.packageName, R.layout.widget_tasks_list)

      rv.setInt(
        R.id.widget_root,
        "setBackgroundResource",
        if (state.isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark
      )

      val titleColor = Color.parseColor(if (state.isLight) "#171A24" else "#EFF1F5")
      val mutedColor = Color.parseColor(if (state.isLight) "#6B7280" else "#8F96A8")
      val primaryColor = Color.parseColor(if (state.isLight) "#4772FA" else "#5B84FF")
      val overdueColor = Color.parseColor(if (state.isLight) "#E5484D" else "#EF5B5B")
      val dividerColor = Color.parseColor(if (state.isLight) "#E4E7ED" else "#262A36")
      val countPillBg = if (state.isLight) R.drawable.widget_count_pill_light else R.drawable.widget_count_pill_dark
      val secondaryFabBg = if (state.isLight) {
        R.drawable.widget_fab_secondary_light
      } else {
        R.drawable.widget_fab_secondary_dark
      }

      val (modeIconRes, modeIconTint) = when (state.activeMode) {
        "unplanned" -> Pair(R.drawable.ic_widget_inbox, primaryColor)
        "overdue" -> Pair(R.drawable.ic_widget_alert, overdueColor)
        "project" -> Pair(R.drawable.ic_widget_folder, primaryColor)
        else -> Pair(R.drawable.ic_widget_calendar, primaryColor)
      }

      rv.setImageViewResource(R.id.widget_mode_icon, modeIconRes)
      rv.setInt(R.id.widget_mode_icon, "setColorFilter", modeIconTint)
      rv.setTextViewText(R.id.widget_header_title, state.headerTitle)
      rv.setTextColor(R.id.widget_header_title, titleColor)
      rv.setInt(R.id.widget_mode_chevron, "setColorFilter", mutedColor)
      rv.setInt(R.id.widget_header_divider, "setBackgroundColor", dividerColor)

      val modeBadgeCount = when (state.activeMode) {
        "unplanned" -> state.unplannedCount
        "overdue" -> state.overdueCount
        "project" -> state.projectCount
        else -> -1
      }
      if (modeBadgeCount >= 0) {
        rv.setViewVisibility(R.id.widget_header_count, View.VISIBLE)
        rv.setTextViewText(R.id.widget_header_count, modeBadgeCount.toString())
        rv.setInt(R.id.widget_header_count, "setBackgroundResource", countPillBg)
        rv.setTextColor(
          R.id.widget_header_count,
          if (state.activeMode == "overdue" && modeBadgeCount > 0) overdueColor else mutedColor
        )
      } else {
        rv.setViewVisibility(R.id.widget_header_count, View.GONE)
      }

      rv.setInt(R.id.widget_btn_refresh, "setColorFilter", mutedColor)
      rv.setInt(R.id.widget_btn_settings, "setColorFilter", mutedColor)

      rv.setInt(R.id.widget_btn_voice, "setBackgroundResource", secondaryFabBg)
      rv.setInt(R.id.widget_btn_voice, "setColorFilter", titleColor)
      rv.setInt(R.id.widget_btn_add, "setColorFilter", Color.WHITE)

      rv.setTextViewText(R.id.widget_empty_title, state.emptyTitle)
      rv.setTextColor(R.id.widget_empty_title, mutedColor)

      bindTimelineStrip(context, rv, state, widgetId, titleColor, mutedColor, primaryColor, countPillBg)

      val addTargetUri = when (state.activeMode) {
        "unplanned" -> "nototasks://add-task?mode=inbox"
        "timeline" -> "nototasks://add-task?date=${state.selectedDateKey}"
        "project" -> if (state.activeProjectId.isNotBlank()) {
          "nototasks://add-task?projectId=${state.activeProjectId}"
        } else {
          "nototasks://add-task"
        }
        else -> "nototasks://add-task"
      }

      val pickerIntent = Intent(context, WidgetModePickerActivity::class.java).apply {
        addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
      }
      val pickerPending = PendingIntent.getActivity(
        context,
        widgetId + 1000,
        pickerIntent,
        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
      )
      rv.setOnClickPendingIntent(R.id.widget_mode_switcher, pickerPending)
      rv.setOnClickPendingIntent(
        R.id.widget_btn_refresh,
        broadcastIntent(context, widgetId + 1100, NotoWidgetPrefs.ACTION_REFRESH_WIDGET)
      )
      rv.setOnClickPendingIntent(
        R.id.widget_btn_settings,
        deepLinkIntent(context, widgetId + 1200, "nototasks://widgets")
      )
      rv.setOnClickPendingIntent(
        R.id.widget_btn_add,
        deepLinkIntent(context, widgetId + 2000, addTargetUri)
      )
      rv.setOnClickPendingIntent(
        R.id.widget_btn_voice,
        deepLinkIntent(context, widgetId + 2500, "nototasks://voice-add")
      )

      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val (isLightRows, rows) = if (preloadedRows != null && preloadedLightRows != null) {
          Pair(preloadedLightRows, preloadedRows)
        } else {
          NotoWidgetPrefs.readParsedActiveRows(context)
        }
        val itemsBuilder = RemoteViews.RemoteCollectionItems.Builder()
          .setHasStableIds(true)
          .setViewTypeCount(2)
        for (idx in rows.indices) {
          val item = rows[idx]
          val itemId = item.id.hashCode().toLong() * 31L + idx
          itemsBuilder.addItem(itemId, WidgetRowBinder.bindRow(context, item, isLightRows))
        }
        rv.setRemoteAdapter(R.id.widget_list_view, itemsBuilder.build())
      } else {
        val serviceIntent = Intent(context, NotoTasksWidgetService::class.java).apply {
          putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
          data = Uri.parse(toUri(Intent.URI_INTENT_SCHEME))
        }
        @Suppress("DEPRECATION")
        rv.setRemoteAdapter(R.id.widget_list_view, serviceIntent)
      }
      rv.setEmptyView(R.id.widget_list_view, R.id.widget_empty_view)

      val rowClickTemplate = Intent(context, NotoTasksWidgetProvider::class.java).apply {
        action = NotoWidgetPrefs.ACTION_ITEM_CLICK
      }
      val mutableFlag = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        PendingIntent.FLAG_MUTABLE
      } else {
        0
      }
      val templatePendingIntent = PendingIntent.getBroadcast(
        context,
        widgetId + 4000,
        rowClickTemplate,
        PendingIntent.FLAG_UPDATE_CURRENT or mutableFlag
      )
      rv.setPendingIntentTemplate(R.id.widget_list_view, templatePendingIntent)

      mgr.updateAppWidget(widgetId, rv)
    }
  }
}
