package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.widget.WidgetCardStyle
import com.notoplus.feature.widget.WidgetLayoutStyle

@Composable
internal fun WidgetGalleryPreviewCard(
    title: String,
    selected: Boolean,
    width: Dp,
    height: Dp,
    onClick: () -> Unit,
    previewContent: @Composable () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val shape = RoundedCornerShape(16.dp)
    Column(
        modifier = Modifier.width(width).clickable(onClick = onClick),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Box(
            modifier = Modifier
                .width(width)
                .height(height)
                .clip(shape)
                .background(c.surface)
                .border(if (selected) 2.dp else 1.dp, if (selected) c.primary else c.border, shape)
                .padding(10.dp),
        ) {
            previewContent()
            if (selected) {
                Box(
                    Modifier.align(Alignment.TopEnd).size(20.dp).clip(CircleShape).background(c.primary),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Check, null, tint = c.onPrimary, modifier = Modifier.size(13.dp))
                }
            }
        }
        Text(
            text = title,
            color = if (selected) c.primary else c.textMuted,
            fontSize = 12.5.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
internal fun WidgetStylePreviewBody(layout: WidgetLayoutStyle, cardStyle: WidgetCardStyle) {
    val c = NotoThemeTokens.colors
    when (layout) {
        WidgetLayoutStyle.COMPACT -> PreviewCompact(cardStyle)
        WidgetLayoutStyle.TODAY_SCHEDULE -> PreviewTodaySchedule()
        WidgetLayoutStyle.NEXT_TASK -> PreviewNextTask()
        WidgetLayoutStyle.STANDARD_LIST -> PreviewStandardList(cardStyle)
        WidgetLayoutStyle.WEEK_AGENDA -> PreviewWeekAgenda()
        WidgetLayoutStyle.MONTH_SPLIT -> PreviewMonthSplit()
        WidgetLayoutStyle.MONTH_GRID -> PreviewMonthGrid()
        WidgetLayoutStyle.COMPLETED_CHART -> PreviewCompletedChart()
    }
    if (cardStyle == WidgetCardStyle.PAPER_GRID) {
        Box(Modifier.fillMaxSize().border(0.5.dp, c.primary.copy(alpha = 0.14f), RoundedCornerShape(8.dp)))
    }
}

@Composable
internal fun PreviewQuickCaptureBody(prompt: String) {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.SpaceBetween) {
        Text(prompt, color = c.textPrimary, fontSize = 11.sp, fontWeight = FontWeight.SemiBold, maxLines = 2)
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.size(34.dp).clip(CircleShape).background(c.primary.copy(alpha = 0.16f)), contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Add, null, tint = c.primary, modifier = Modifier.size(18.dp))
            }
            Box(Modifier.size(34.dp).clip(CircleShape).background(c.info.copy(alpha = 0.16f)), contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Mic, null, tint = c.info, modifier = Modifier.size(17.dp))
            }
        }
    }
}

@Composable
private fun PreviewCompact(cardStyle: WidgetCardStyle) {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Text("Hôm nay", color = c.primary, fontSize = 11.sp, fontWeight = FontWeight.Bold)
        listOf(c.primary, c.success, c.warning).forEachIndexed { idx, tint ->
            val bg = if (cardStyle == WidgetCardStyle.COLOR_BANDS) tint.copy(alpha = 0.18f) else Color.Transparent
            Row(
                Modifier.fillMaxWidth().clip(RoundedCornerShape(5.dp)).background(bg).padding(horizontal = 4.dp, vertical = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(5.dp),
            ) {
                Box(Modifier.size(7.dp).border(1.2.dp, tint, RoundedCornerShape(2.dp)))
                Box(Modifier.weight(1f).height(6.dp).clip(RoundedCornerShape(3.dp)).background(c.textPrimary.copy(alpha = 0.25f + idx * 0.08f)))
            }
        }
    }
}

@Composable
private fun PreviewTodaySchedule() {
    val c = NotoThemeTokens.colors
    Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Column(Modifier.width(56.dp).fillMaxHeight(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.SpaceBetween) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text("31", color = c.textPrimary, fontSize = 22.sp, fontWeight = FontWeight.Bold)
                Text("T5 · 23/11", color = c.primary, fontSize = 9.sp, fontWeight = FontWeight.Medium)
            }
            Box(Modifier.size(22.dp).clip(CircleShape).background(c.primary), contentAlignment = Alignment.Center) {
                Icon(Icons.Rounded.Add, null, tint = c.onPrimary, modifier = Modifier.size(13.dp))
            }
        }
        Box(Modifier.width(1.dp).fillMaxHeight().background(c.border))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(7.dp)) {
            repeat(3) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                    Box(Modifier.size(8.dp).border(1.dp, c.primary, CircleShape))
                    Box(Modifier.weight(1f).height(6.dp).clip(RoundedCornerShape(3.dp)).background(c.textMuted.copy(alpha = 0.35f)))
                    Text("0${8 + it}:00", color = c.textMuted, fontSize = 8.5.sp)
                }
            }
        }
    }
}

@Composable
private fun PreviewNextTask() {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxSize(), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.SpaceBetween) {
        Text("Việc tiếp theo", color = c.primary, fontSize = 10.sp, fontWeight = FontWeight.Bold)
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text("<  Đọc sách  >", color = c.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.Bold)
            Text("15:00", color = c.textMuted, fontSize = 9.5.sp)
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
            Box(Modifier.weight(1f).height(20.dp).clip(RoundedCornerShape(8.dp)).background(c.surfaceSecondary))
            Box(Modifier.weight(1f).height(20.dp).clip(RoundedCornerShape(8.dp)).background(c.primary))
        }
    }
}

@Composable
private fun PreviewStandardList(cardStyle: WidgetCardStyle) {
    val c = NotoThemeTokens.colors
    val tints = listOf(c.primary, c.info, c.success, c.warning)
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(5.dp)) {
        Text("Hôm nay", color = c.textPrimary, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
        tints.forEachIndexed { idx, tint ->
            val bg = if (cardStyle == WidgetCardStyle.COLOR_BANDS) tint.copy(alpha = 0.18f) else Color.Transparent
            Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(4.dp)).background(bg).padding(horizontal = 4.dp, vertical = 2.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Box(Modifier.size(8.dp).border(1.2.dp, tint, RoundedCornerShape(2.dp)))
                    Box(Modifier.weight(1f).height(6.dp).clip(RoundedCornerShape(3.dp)).background(c.textPrimary.copy(alpha = 0.28f)))
                    Text("0${8 + idx}:00", color = c.textMuted, fontSize = 8.5.sp)
                }
                if (cardStyle == WidgetCardStyle.RULED) {
                    Spacer(Modifier.height(3.dp))
                    Box(Modifier.fillMaxWidth().height(0.8.dp).background(c.border))
                }
            }
        }
    }
}

@Composable
private fun PreviewWeekAgenda() {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            listOf("T2", "T3", "T4", "T5", "T6", "T7", "CN").forEachIndexed { i, d ->
                Box(
                    Modifier.size(18.dp, 24.dp).clip(RoundedCornerShape(6.dp)).background(if (i == 3) c.primary else c.surfaceSecondary),
                    contentAlignment = Alignment.Center,
                ) {
                    Text(d, color = if (i == 3) c.onPrimary else c.textMuted, fontSize = 7.5.sp, fontWeight = FontWeight.Bold)
                }
            }
        }
        repeat(3) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                Box(Modifier.size(8.dp).border(1.2.dp, c.primary, RoundedCornerShape(2.dp)))
                Box(Modifier.weight(1f).height(6.dp).clip(RoundedCornerShape(3.dp)).background(c.textPrimary.copy(alpha = 0.28f)))
            }
        }
    }
}

@Composable
private fun PreviewMonthSplit() {
    val c = NotoThemeTokens.colors
    Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Column(Modifier.weight(1.05f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Text("Thg 12", color = c.primary, fontSize = 9.5.sp, fontWeight = FontWeight.Bold)
            repeat(4) { r ->
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    repeat(7) { col ->
                        Box(Modifier.size(9.dp).clip(CircleShape).background(if (r == 1 && col == 3) c.primary else c.surfaceSecondary))
                    }
                }
            }
        }
        Box(Modifier.width(1.dp).fillMaxHeight().background(c.border))
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            repeat(3) {
                Box(Modifier.fillMaxWidth().height(7.dp).clip(RoundedCornerShape(3.dp)).background(c.primary.copy(alpha = 0.22f)))
            }
        }
    }
}

@Composable
private fun PreviewMonthGrid() {
    val c = NotoThemeTokens.colors
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text("Tháng 12, 2026", color = c.textPrimary, fontSize = 10.sp, fontWeight = FontWeight.Bold)
        repeat(4) { r ->
            Row(Modifier.fillMaxWidth().weight(1f), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
                repeat(7) { col ->
                    Column(Modifier.weight(1f).fillMaxHeight().border(0.5.dp, c.border).padding(1.5.dp), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                        Box(Modifier.size(5.dp).clip(CircleShape).background(if (r == 1 && col == 3) c.primary else c.textMuted.copy(alpha = 0.4f)))
                        if ((r + col) % 4 == 1) {
                            Box(Modifier.fillMaxWidth().height(4.dp).clip(RoundedCornerShape(2.dp)).background(c.primary.copy(alpha = 0.45f)))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun PreviewCompletedChart() {
    val c = NotoThemeTokens.colors
    val heights = listOf(0.45f, 0.35f, 0.65f, 0.8f, 0.55f, 0.72f, 0.95f)
    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.SpaceBetween) {
        Text("7 ngày gần nhất", color = c.textPrimary, fontSize = 10.sp, fontWeight = FontWeight.Bold)
        Row(Modifier.fillMaxWidth().height(64.dp), horizontalArrangement = Arrangement.SpaceEvenly, verticalAlignment = Alignment.Bottom) {
            heights.forEachIndexed { i, f ->
                Box(
                    Modifier
                        .width(11.dp)
                        .fillMaxHeight(f)
                        .clip(RoundedCornerShape(topStart = 4.dp, topEnd = 4.dp))
                        .background(if (i == heights.lastIndex) c.primary else c.primary.copy(alpha = 0.55f)),
                )
            }
        }
    }
}
