package com.notoplus.feature.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.widget.RemoteViews
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.i18n.NotoStrings
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import uniffi.notoplus_mobile_ffi.MobileTaskViewMode

class NotoQuickAddWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val pending = goAsync()
        val appCtx = context.applicationContext
        val ids = appWidgetIds.copyOf()
        NotoTasksWidgetProvider.launchWidgetIo(pending) {
            AlarmReliabilityHelper.syncFromWidgetTick(appCtx)
            for (id in ids) {
                updateQuickWidget(appCtx, appWidgetManager, id)
            }
        }
    }

    companion object {
        internal fun formatCompactLunar(raw: String): String {
            val clean = raw.trim()
                .removePrefix("Mùng ")
                .removeSuffix(" ÂL")
                .trim()
            return clean.ifEmpty { raw.trim() }
        }

        fun refreshAllQuickWidgets(context: Context) {
            val mgr = AppWidgetManager.getInstance(context)
            val ids = mgr.getAppWidgetIds(ComponentName(context, NotoQuickAddWidgetProvider::class.java))
            for (id in ids) {
                updateQuickWidget(context, mgr, id)
            }
        }

        private fun updateQuickWidget(context: Context, mgr: AppWidgetManager, widgetId: Int) {
            val rv = RemoteViews(context.packageName, R.layout.widget_quick_add)
            val isLight = WidgetStatePrefs.isLightTheme(context)
            val appLocale = NotoCoreRuntime.readLocale(context)
            val s = NotoStrings.forLocale(appLocale)
            val dash = NotoCoreRuntime.tasksEngine(context)
                .buildWidgetDashboard(MobileTaskViewMode.TIMELINE, System.currentTimeMillis(), appLocale.wire)

            val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(241, 245, 249)
            val mutedFg = if (isLight) Color.rgb(100, 116, 139) else Color.rgb(148, 163, 184)
            val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
            val danger = if (isLight) Color.rgb(229, 72, 77) else Color.rgb(239, 91, 91)
            val softBg = if (isLight) R.drawable.widget_btn_soft_light else R.drawable.widget_btn_soft_dark
            val primaryTileBg = if (isLight) R.drawable.widget_quick_tile_primary_light else R.drawable.widget_quick_tile_primary_dark

            rv.setInt(R.id.quick_widget_root, "setBackgroundResource", if (isLight) R.drawable.widget_bg_light else R.drawable.widget_bg_dark)
            rv.setInt(R.id.quick_btn_add, "setBackgroundResource", softBg)
            rv.setInt(R.id.quick_tile_today, "setBackgroundResource", primaryTileBg)
            rv.setInt(R.id.quick_tile_calendar, "setBackgroundResource", softBg)
            rv.setInt(R.id.quick_tile_inbox, "setBackgroundResource", softBg)
            rv.setInt(R.id.quick_tile_overdue, "setBackgroundResource", softBg)

            rv.setInt(R.id.quick_add_plus_icon, "setColorFilter", accent)
            rv.setInt(R.id.quick_icon_today, "setColorFilter", accent)
            rv.setInt(R.id.quick_icon_calendar, "setColorFilter", accent)
            rv.setInt(R.id.quick_icon_inbox, "setColorFilter", mutedFg)
            val overdueColor = if (dash.overdueCount > 0) danger else mutedFg
            rv.setInt(R.id.quick_icon_overdue, "setColorFilter", overdueColor)

            rv.setTextViewText(R.id.quick_btn_add_label, s.quickAddTitle)
            rv.setTextColor(R.id.quick_btn_add_label, mutedFg)
            rv.setTextViewText(R.id.quick_label_today, s.tabToday)
            rv.setTextColor(R.id.quick_label_today, primaryFg)
            rv.setTextViewText(R.id.quick_label_calendar, s.tabCalendar)
            rv.setTextColor(R.id.quick_label_calendar, mutedFg)
            rv.setTextViewText(R.id.quick_label_inbox, s.tabInbox)
            rv.setTextColor(R.id.quick_label_inbox, mutedFg)
            rv.setTextViewText(R.id.quick_label_overdue, s.tabOverdue)
            rv.setTextColor(R.id.quick_label_overdue, overdueColor)

            rv.setTextViewText(R.id.quick_count_today, dash.todayCount.toString())
            rv.setTextColor(R.id.quick_count_today, accent)
            rv.setTextViewText(R.id.quick_count_calendar, formatCompactLunar(dash.lunarToday))
            rv.setTextColor(R.id.quick_count_calendar, primaryFg)
            rv.setTextViewText(R.id.quick_count_inbox, dash.inboxCount.toString())
            rv.setTextColor(R.id.quick_count_inbox, primaryFg)
            rv.setTextViewText(R.id.quick_count_overdue, dash.overdueCount.toString())
            rv.setTextColor(R.id.quick_count_overdue, overdueColor)

            rv.setOnClickPendingIntent(R.id.quick_btn_add, NotoTasksWidgetProvider.deepLinkPi(context, 730, "nototasks://quick-add"))
            val voicePi = PendingIntent.getActivity(
                context, 731,
                Intent(context, QuickVoiceActivity::class.java).apply { addFlags(Intent.FLAG_ACTIVITY_NEW_TASK) },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            rv.setOnClickPendingIntent(R.id.quick_btn_voice, voicePi)
            rv.setOnClickPendingIntent(R.id.quick_tile_today, NotoTasksWidgetProvider.deepLinkPi(context, 732, "nototasks://today"))
            rv.setOnClickPendingIntent(R.id.quick_tile_calendar, NotoTasksWidgetProvider.deepLinkPi(context, 733, "nototasks://calendar"))
            rv.setOnClickPendingIntent(R.id.quick_tile_inbox, NotoTasksWidgetProvider.deepLinkPi(context, 734, "nototasks://inbox"))
            rv.setOnClickPendingIntent(R.id.quick_tile_overdue, NotoTasksWidgetProvider.deepLinkPi(context, 735, "nototasks://overdue"))
            mgr.updateAppWidget(widgetId, rv)
        }
    }
}
