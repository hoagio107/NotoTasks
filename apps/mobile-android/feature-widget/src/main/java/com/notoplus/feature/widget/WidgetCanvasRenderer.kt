package com.notoplus.feature.widget

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Typeface
import uniffi.notoplus_mobile_ffi.TaskRowDto
import uniffi.notoplus_mobile_ffi.TasksStatisticsDto
import uniffi.notoplus_mobile_ffi.WeekDayCellDto
import java.util.Calendar

internal object WidgetCanvasRenderer {
    fun renderFullMonthGridBitmap(
        cells: List<WeekDayCellDto>,
        tasksByDayKey: Map<Int, List<TaskRowDto>>,
        selectedMs: Long,
        weekdays: List<String>,
        isLight: Boolean,
        showLunar: Boolean,
    ): Bitmap {
        val w = 840
        val h = 760
        val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
        val gridLine = if (isLight) Color.argb(36, 0, 0, 0) else Color.argb(36, 255, 255, 255)

        val colW = w / 7f
        val headH = 42f
        val rowH = (h - headH) / 6f

        val linePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = gridLine
            strokeWidth = 1.5f
        }
        val dowPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = mutedFg
            textSize = 22f
            textAlign = Paint.Align.CENTER
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }
        for (i in 0 until 7) {
            canvas.drawText(weekdays.getOrElse(i) { "" }, i * colW + colW * 0.5f, 29f, dowPaint)
        }

        val selMonth = Calendar.getInstance().apply { timeInMillis = selectedMs }.get(Calendar.MONTH)
        val dayPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            textSize = 22f
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }
        val lunarPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            textSize = 15f
            textAlign = Paint.Align.RIGHT
        }
        val chipBgPaint = Paint(Paint.ANTI_ALIAS_FLAG)
        val chipTextPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            textSize = 16.5f
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }

        for (idx in 0 until minOf(42, cells.size)) {
            val cell = cells[idx]
            val c = idx % 7
            val r = idx / 7
            val x = c * colW
            val y = headH + r * rowH
            canvas.drawLine(x, y, x + colW, y, linePaint)
            if (c > 0) canvas.drawLine(x, y, x, y + rowH, linePaint)

            val cal = Calendar.getInstance().apply { timeInMillis = cell.dateMs }
            val inMonth = cal.get(Calendar.MONTH) == selMonth
            val key = cal.get(Calendar.YEAR) * 10_000 + (cal.get(Calendar.MONTH) + 1) * 100 + cal.get(Calendar.DAY_OF_MONTH)

            if (cell.isToday) {
                chipBgPaint.color = accent
                canvas.drawCircle(x + 22f, y + 20f, 15f, chipBgPaint)
                dayPaint.color = Color.WHITE
            } else {
                dayPaint.color = if (inMonth) primaryFg else Color.argb(100, Color.red(mutedFg), Color.green(mutedFg), Color.blue(mutedFg))
            }
            dayPaint.textAlign = if (cell.isToday) Paint.Align.CENTER else Paint.Align.LEFT
            canvas.drawText(cell.solarDay.toString(), if (cell.isToday) x + 22f else x + 8f, y + 27f, dayPaint)

            if (showLunar) {
                lunarPaint.color = mutedFg
                canvas.drawText(cell.lunarLabel, x + colW - 6f, y + 25f, lunarPaint)
            }

            val dayTasks = tasksByDayKey[key].orEmpty()
            var chipY = y + 40f
            for (t in dayTasks.take(3)) {
                val base = WidgetRowBuilder.parseColorOrNull(t.projectColor) ?: WidgetRowBuilder.priorityRgb(t.priority)
                chipBgPaint.color = Color.argb(if (t.completed) 42 else 74, Color.red(base), Color.green(base), Color.blue(base))
                val chipRect = RectF(x + 4f, chipY, x + colW - 4f, chipY + 24f)
                canvas.drawRoundRect(chipRect, 6f, 6f, chipBgPaint)
                chipTextPaint.color = if (t.completed) mutedFg else primaryFg
                val title = if (t.title.length > 10) t.title.take(9) + "…" else t.title
                canvas.drawText(title, x + 9f, chipY + 17.5f, chipTextPaint)
                chipY += 27f
            }
        }
        return bmp
    }

    fun renderCompletedChartBitmap(
        stats: TasksStatisticsDto,
        isLight: Boolean,
        isEn: Boolean,
    ): Bitmap {
        val w = 780
        val h = 340
        val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        val primaryFg = if (isLight) Color.rgb(23, 26, 36) else Color.rgb(239, 241, 245)
        val mutedFg = if (isLight) Color.rgb(107, 114, 128) else Color.rgb(143, 150, 168)
        val accent = if (isLight) Color.rgb(71, 114, 250) else Color.rgb(91, 132, 255)
        val track = if (isLight) Color.argb(26, 0, 0, 0) else Color.argb(30, 255, 255, 255)
        val legendPalette = intArrayOf(
            accent,
            Color.rgb(16, 185, 129),
            Color.rgb(245, 158, 11),
            Color.rgb(168, 85, 247),
            Color.rgb(239, 68, 68),
        )

        val buckets = stats.buckets.takeLast(7)
        val maxVal = (buckets.maxOfOrNull { it.completed } ?: 1u).coerceAtLeast(1u).toFloat()
        val chartW = if (stats.byProject.isNotEmpty()) w * 0.62f else w - 24f
        val colW = chartW / maxOf(1, buckets.size)
        val baseY = h - 42f
        val maxBarH = h - 98f

        val barPaint = Paint(Paint.ANTI_ALIAS_FLAG)
        val lblPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = mutedFg
            textSize = 22f
            textAlign = Paint.Align.CENTER
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }
        val cntPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = primaryFg
            textSize = 20f
            textAlign = Paint.Align.CENTER
            typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }

        buckets.forEachIndexed { idx, bucket ->
            val cx = 12f + idx * colW + colW * 0.5f
            val barW = (colW * 0.48f).coerceIn(22f, 44f)
            val ratio = bucket.completed.toFloat() / maxVal
            val barH = if (bucket.completed > 0u) (maxBarH * ratio).coerceAtLeast(18f) else 10f
            val top = baseY - barH
            barPaint.color = when {
                bucket.completed == 0u -> track
                idx == buckets.lastIndex -> accent
                else -> Color.argb(175, Color.red(accent), Color.green(accent), Color.blue(accent))
            }
            canvas.drawRoundRect(RectF(cx - barW * 0.5f, top, cx + barW * 0.5f, baseY), 10f, 10f, barPaint)
            if (bucket.completed > 0u) {
                canvas.drawText(bucket.completed.toString(), cx, top - 8f, cntPaint)
            }
            val shortLbl = bucket.label.take(5)
            canvas.drawText(shortLbl, cx, h - 12f, lblPaint)
        }

        if (stats.byProject.isNotEmpty()) {
            val legX = chartW + 24f
            var legY = 46f
            val dotPaint = Paint(Paint.ANTI_ALIAS_FLAG)
            val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                color = primaryFg
                textSize = 22f
            }
            val numPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
                color = mutedFg
                textSize = 21f
                textAlign = Paint.Align.RIGHT
                typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
            }
            stats.byProject.take(5).forEachIndexed { i, proj ->
                dotPaint.color = legendPalette[i % legendPalette.size]
                canvas.drawCircle(legX + 8f, legY - 7f, 7f, dotPaint)
                val name = proj.projectName.ifBlank { if (isEn) "No project" else "Không danh mục" }
                val trimmed = if (name.length > 13) name.take(12) + "…" else name
                canvas.drawText(trimmed, legX + 24f, legY, textPaint)
                canvas.drawText(proj.completed.toString(), w - 14f, legY, numPaint)
                legY += 54f
            }
        }
        return bmp
    }
}
