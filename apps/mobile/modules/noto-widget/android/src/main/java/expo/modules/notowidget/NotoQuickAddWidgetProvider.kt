package expo.modules.notowidget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.widget.RemoteViews

class NotoQuickAddWidgetProvider : AppWidgetProvider() {

  override fun onUpdate(
    context: Context,
    appWidgetManager: AppWidgetManager,
    appWidgetIds: IntArray
  ) {
    NotoWidgetPrefs.pruneStaleSnapshotTasksForToday(context)
    for (widgetId in appWidgetIds) {
      updateQuickWidget(context, appWidgetManager, widgetId)
    }
  }

  companion object {
    fun refreshAllQuickWidgets(context: Context) {
      val mgr = AppWidgetManager.getInstance(context)
      val ids = mgr.getAppWidgetIds(ComponentName(context, NotoQuickAddWidgetProvider::class.java))
      for (id in ids) {
        updateQuickWidget(context, mgr, id)
      }
    }

    private fun deepLinkPendingIntent(context: Context, reqCode: Int, uri: String): PendingIntent {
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

    fun updateQuickWidget(context: Context, mgr: AppWidgetManager, widgetId: Int) {
      val state = NotoWidgetPrefs.readDashboardState(context)
      val rv = RemoteViews(context.packageName, R.layout.widget_quick_add)

      val bgRes = if (state.isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark
      val softTile = if (state.isLight) R.drawable.widget_btn_soft_light else R.drawable.widget_btn_soft_dark
      val primaryTile = if (state.isLight) {
        R.drawable.widget_quick_tile_primary_light
      } else {
        R.drawable.widget_quick_tile_primary_dark
      }

      val titleColor = Color.parseColor(if (state.isLight) "#171A24" else "#EFF1F5")
      val mutedColor = Color.parseColor(if (state.isLight) "#6B7280" else "#8F96A8")
      val indigoColor = Color.parseColor(if (state.isLight) "#4772FA" else "#5B84FF")
      val overdueColor = Color.parseColor(
        if (state.overdueCount > 0) {
          if (state.isLight) "#E5484D" else "#EF5B5B"
        } else {
          if (state.isLight) "#6B7280" else "#8F96A8"
        }
      )

      rv.setInt(R.id.quick_widget_root, "setBackgroundResource", bgRes)
      rv.setInt(R.id.quick_btn_add, "setBackgroundResource", softTile)
      rv.setInt(R.id.quick_add_plus_icon, "setColorFilter", indigoColor)
      rv.setTextViewText(R.id.quick_btn_add_label, state.quickAddPrompt)
      rv.setTextColor(R.id.quick_btn_add_label, mutedColor)
      rv.setInt(R.id.quick_btn_voice, "setColorFilter", Color.WHITE)

      rv.setInt(R.id.quick_tile_today, "setBackgroundResource", primaryTile)
      rv.setInt(R.id.quick_icon_today, "setColorFilter", indigoColor)
      rv.setTextViewText(R.id.quick_count_today, state.todayCount.toString())
      rv.setTextColor(R.id.quick_count_today, indigoColor)
      rv.setTextViewText(R.id.quick_label_today, state.todayLabel)
      rv.setTextColor(R.id.quick_label_today, titleColor)

      rv.setInt(R.id.quick_tile_calendar, "setBackgroundResource", softTile)
      rv.setInt(R.id.quick_icon_calendar, "setColorFilter", titleColor)
      rv.setTextViewText(R.id.quick_count_calendar, NotoWidgetPrefs.currentShortDateLabel())
      rv.setTextColor(R.id.quick_count_calendar, titleColor)
      rv.setTextViewText(R.id.quick_label_calendar, state.calendarLabel)
      rv.setTextColor(R.id.quick_label_calendar, mutedColor)

      rv.setInt(R.id.quick_tile_inbox, "setBackgroundResource", softTile)
      rv.setInt(R.id.quick_icon_inbox, "setColorFilter", titleColor)
      rv.setTextViewText(R.id.quick_count_inbox, state.unplannedCount.toString())
      rv.setTextColor(R.id.quick_count_inbox, titleColor)
      rv.setTextViewText(R.id.quick_label_inbox, state.inboxLabel)
      rv.setTextColor(R.id.quick_label_inbox, mutedColor)

      rv.setInt(R.id.quick_tile_overdue, "setBackgroundResource", softTile)
      rv.setInt(R.id.quick_icon_overdue, "setColorFilter", overdueColor)
      rv.setTextViewText(R.id.quick_count_overdue, state.overdueCount.toString())
      rv.setTextColor(R.id.quick_count_overdue, overdueColor)
      rv.setTextViewText(R.id.quick_label_overdue, state.overdueLabel)
      rv.setTextColor(R.id.quick_label_overdue, if (state.overdueCount > 0) overdueColor else mutedColor)

      rv.setOnClickPendingIntent(
        R.id.quick_btn_add,
        deepLinkPendingIntent(context, widgetId + 5000, "nototasks://add-task")
      )
      rv.setOnClickPendingIntent(
        R.id.quick_btn_voice,
        deepLinkPendingIntent(context, widgetId + 5500, "nototasks://voice-add")
      )
      rv.setOnClickPendingIntent(
        R.id.quick_tile_today,
        deepLinkPendingIntent(context, widgetId + 6000, "nototasks://today")
      )
      rv.setOnClickPendingIntent(
        R.id.quick_tile_calendar,
        deepLinkPendingIntent(context, widgetId + 6500, "nototasks://calendar")
      )
      rv.setOnClickPendingIntent(
        R.id.quick_tile_inbox,
        deepLinkPendingIntent(context, widgetId + 7000, "nototasks://inbox")
      )
      rv.setOnClickPendingIntent(
        R.id.quick_tile_overdue,
        deepLinkPendingIntent(context, widgetId + 7500, "nototasks://overdue")
      )

      mgr.updateAppWidget(widgetId, rv)
    }
  }
}
