package com.notoplus.feature.widget

import android.content.Context
import android.graphics.Color
import android.widget.RemoteViews
import uniffi.notoplus_mobile_ffi.WeekDayCellDto
import java.util.Calendar

internal object WidgetMonthSplitBinder {
    private val DOW_IDS = intArrayOf(
        R.id.ms_dow_0, R.id.ms_dow_1, R.id.ms_dow_2, R.id.ms_dow_3,
        R.id.ms_dow_4, R.id.ms_dow_5, R.id.ms_dow_6,
    )

    private val DAY_IDS = intArrayOf(
        R.id.ms_d0, R.id.ms_d1, R.id.ms_d2, R.id.ms_d3, R.id.ms_d4, R.id.ms_d5, R.id.ms_d6,
        R.id.ms_d7, R.id.ms_d8, R.id.ms_d9, R.id.ms_d10, R.id.ms_d11, R.id.ms_d12, R.id.ms_d13,
        R.id.ms_d14, R.id.ms_d15, R.id.ms_d16, R.id.ms_d17, R.id.ms_d18, R.id.ms_d19, R.id.ms_d20,
        R.id.ms_d21, R.id.ms_d22, R.id.ms_d23, R.id.ms_d24, R.id.ms_d25, R.id.ms_d26, R.id.ms_d27,
        R.id.ms_d28, R.id.ms_d29, R.id.ms_d30, R.id.ms_d31, R.id.ms_d32, R.id.ms_d33, R.id.ms_d34,
        R.id.ms_d35, R.id.ms_d36, R.id.ms_d37, R.id.ms_d38, R.id.ms_d39, R.id.ms_d40, R.id.ms_d41,
    )

    fun bindInteractiveCells(
        context: Context,
        views: RemoteViews,
        cells: List<WeekDayCellDto>,
        selectedMs: Long,
        weekdays: List<String>,
        isLight: Boolean,
    ) {
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val faintFg = Color.argb(115, Color.red(mutedFg), Color.green(mutedFg), Color.blue(mutedFg))
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)

        for (i in 0 until 7) {
            views.setTextViewText(DOW_IDS[i], weekdays.getOrElse(i) { "" })
            views.setTextColor(DOW_IDS[i], mutedFg)
        }

        val selCal = Calendar.getInstance().apply { timeInMillis = selectedMs }
        val selMonth = selCal.get(Calendar.MONTH)
        val cellCal = Calendar.getInstance()

        for (idx in 0 until minOf(42, cells.size)) {
            val cell = cells[idx]
            val id = DAY_IDS[idx]
            cellCal.timeInMillis = cell.dateMs
            val inMonth = cellCal.get(Calendar.MONTH) == selMonth

            val label = if (cell.hasTasks) "${cell.solarDay}•" else cell.solarDay.toString()
            views.setTextViewText(id, label)

            val bgRes = when {
                cell.isSelected -> R.drawable.widget_day_selected
                cell.isToday -> if (isLight) R.drawable.widget_day_today_light else R.drawable.widget_day_today_dark
                else -> 0
            }
            views.setInt(id, "setBackgroundResource", bgRes)

            val fg = when {
                cell.isSelected -> Color.WHITE
                cell.isToday -> accent
                cell.hasTasks && inMonth -> accent
                inMonth -> primaryFg
                else -> faintFg
            }
            views.setTextColor(id, fg)
            views.setOnClickPendingIntent(
                id,
                NotoTasksWidgetProvider.broadcastPi(context, 800 + idx, WidgetStatePrefs.ACTION_SELECT_DATE) {
                    putExtra(WidgetStatePrefs.EXTRA_DATE_MS, cell.dateMs)
                },
            )
        }
    }
}
