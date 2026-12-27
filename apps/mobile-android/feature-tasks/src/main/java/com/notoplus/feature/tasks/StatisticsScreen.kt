package com.notoplus.feature.tasks

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ShowChart
import androidx.compose.material.icons.rounded.BarChart
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoProgressBar
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.MobileStatsRange

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun StatisticsScreen(state: TasksUiState, vm: TasksViewModel) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val stats = state.statistics
    val ranges = MobileStatsRange.entries
    val rangeLabels = listOf(s.statsRange7d, s.statsRange30d, s.statsRangeMonth, s.statsRangeYear)
    var metricIndex by remember { mutableIntStateOf(0) }
    var chartStyleIndex by remember { mutableIntStateOf(0) }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabStats,
            subtitle = s.workspaceStatsDesc,
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
        )
        NotoDivider(inset = 0.dp)
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 36.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (stats != null) {
                item {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            StatMetricCard(s.statsDone, "${stats.completedTasks}", c.success, Modifier.weight(1f))
                            StatMetricCard(s.statsActive, "${stats.activeTasks}", c.info, Modifier.weight(1f))
                        }
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            StatMetricCard(s.statsOverdue, "${stats.overdueTasks}", c.destructive, Modifier.weight(1f))
                            StatMetricCard(s.statsCompletionRateLabel, "${stats.completionRatePct}%", c.primary, Modifier.weight(1f))
                        }
                    }
                }
                if (stats.buckets.isNotEmpty()) {
                    item {
                        val seriesColor = when (metricIndex) {
                            1 -> c.primary
                            2 -> c.destructive
                            else -> c.success
                        }
                        val values = stats.buckets.map { b ->
                            when (metricIndex) {
                                1 -> b.created.toInt()
                                2 -> b.overdue.toInt()
                                else -> b.completed.toInt()
                            }
                        }
                        val maxInt = values.maxOrNull()?.coerceAtLeast(1) ?: 1
                        val midInt = (maxInt + 1) / 2
                        val gridColor = c.border.copy(alpha = 0.65f)
                        val dash = remember { PathEffect.dashPathEffect(floatArrayOf(8f, 8f), 0f) }

                        NotoCard {
                            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text(s.statsTrendTitle, color = c.textPrimary, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                                NotoSegmentedControl(
                                    labels = listOf(s.statsMetricCompleted, s.statsMetricCreated, s.statsMetricOverdue),
                                    selectedIndex = metricIndex,
                                    onSelect = { metricIndex = it },
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                NotoSegmentedControl(
                                    labels = rangeLabels,
                                    selectedIndex = ranges.indexOf(state.statsRange).coerceAtLeast(0),
                                    onSelect = { idx -> ranges.getOrNull(idx)?.let { vm.setStatsRange(it) } },
                                    modifier = Modifier.fillMaxWidth(),
                                )
                                NotoSegmentedControl(
                                    labels = listOf(s.statsChartBar, s.statsChartLine),
                                    icons = listOf(Icons.Rounded.BarChart, Icons.AutoMirrored.Rounded.ShowChart),
                                    selectedIndex = chartStyleIndex,
                                    onSelect = { chartStyleIndex = it },
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                            Spacer(Modifier.height(14.dp))
                            Row(modifier = Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                                Column(
                                    modifier = Modifier.width(26.dp).height(160.dp),
                                    verticalArrangement = Arrangement.SpaceBetween,
                                    horizontalAlignment = Alignment.End,
                                ) {
                                    Text("$maxInt", color = c.textMuted, fontSize = 10.sp)
                                    Text("$midInt", color = c.textMuted, fontSize = 10.sp)
                                    Text("0", color = c.textMuted, fontSize = 10.sp)
                                }
                                Spacer(Modifier.width(8.dp))
                                Canvas(modifier = Modifier.weight(1f).height(160.dp)) {
                                    for (step in 0..2) {
                                        val y = size.height * (step / 2f)
                                        drawLine(gridColor, Offset(0f, y), Offset(size.width, y), strokeWidth = 1f, pathEffect = dash)
                                    }
                                    val count = values.size.coerceAtLeast(1)
                                    val slotW = size.width / count
                                    if (chartStyleIndex == 0) {
                                        val barW = (slotW * 0.56f).coerceIn(4f, 26f)
                                        values.forEachIndexed { idx, v ->
                                            val h = (v.toFloat() / maxInt.toFloat()) * (size.height - 8f)
                                            val x = idx * slotW + (slotW - barW) / 2f
                                            if (h > 0f) {
                                                drawRoundRect(seriesColor, Offset(x, size.height - h), Size(barW, h), CornerRadius(6f, 6f))
                                            }
                                        }
                                    } else {
                                        val pts = values.mapIndexed { idx, v ->
                                            val x = if (count == 1) size.width / 2f else idx * slotW + slotW / 2f
                                            val y = size.height - (v.toFloat() / maxInt.toFloat()) * (size.height - 12f) - 4f
                                            Offset(x, y)
                                        }
                                        if (pts.size >= 2) {
                                            val linePath = Path().apply {
                                                moveTo(pts.first().x, pts.first().y)
                                                for (i in 1 until pts.size) lineTo(pts[i].x, pts[i].y)
                                            }
                                            val fillPath = Path().apply {
                                                addPath(linePath)
                                                lineTo(pts.last().x, size.height)
                                                lineTo(pts.first().x, size.height)
                                                close()
                                            }
                                            drawPath(fillPath, seriesColor.copy(alpha = 0.14f))
                                            drawPath(linePath, seriesColor, style = Stroke(width = 5f, cap = StrokeCap.Round))
                                        }
                                        pts.forEach { pt -> drawCircle(seriesColor, radius = 6f, center = pt) }
                                    }
                                }
                            }
                            Spacer(Modifier.height(6.dp))
                            val stride = ((stats.buckets.size - 1) / 4).coerceAtLeast(1)
                            val xIndices = (stats.buckets.indices step stride).toList().let { list ->
                                if (list.lastOrNull() != stats.buckets.lastIndex) list + stats.buckets.lastIndex else list
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(start = 34.dp),
                                horizontalArrangement = Arrangement.SpaceBetween,
                            ) {
                                for (i in xIndices) {
                                    Text(stats.buckets[i].label, color = c.textMuted, fontSize = 10.sp, textAlign = TextAlign.Center)
                                }
                            }
                        }
                    }
                }
                if (stats.byPriority.isNotEmpty()) {
                    item {
                        NotoCard {
                            Text(s.statsByPriority, color = c.textPrimary, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                            Spacer(Modifier.height(8.dp))
                            FlowRow(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                for (row in stats.byPriority) {
                                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                                        Box(Modifier.size(8.dp).clip(CircleShape).background(priorityToneColor(row.priority, c)))
                                        Text("${TaskDateHelpers.priorityLabel(row.priority, s)}: ${row.count}", color = c.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                                    }
                                }
                            }
                        }
                    }
                }
                if (stats.byProject.isNotEmpty()) {
                    item {
                        NotoCard {
                            Text(s.statsByProject, color = c.textPrimary, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
                            Spacer(Modifier.height(8.dp))
                            for ((idx, p) in stats.byProject.withIndex()) {
                                val ratio = if (p.total > 0u) p.completed.toFloat() / p.total.toFloat() else 0f
                                Column(Modifier.fillMaxWidth().padding(vertical = 6.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                                        Text(p.projectName, color = c.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                                        Text("${p.completed}/${p.total}", color = c.textMuted, fontSize = 13.sp)
                                    }
                                    NotoProgressBar(progress = ratio, color = if (p.total > 0u && p.completed == p.total) c.success else c.primary)
                                }
                                if (idx < stats.byProject.lastIndex) NotoDivider(inset = 0.dp)
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun StatMetricCard(label: String, value: String, tone: Color, modifier: Modifier = Modifier) {
    val c = NotoThemeTokens.colors
    NotoCard(modifier = modifier) {
        Text(label, color = c.textMuted, fontSize = 12.sp, fontWeight = FontWeight.Medium)
        Spacer(Modifier.height(4.dp))
        Text(value, color = tone, fontSize = 20.sp, fontWeight = FontWeight.Bold)
    }
}
