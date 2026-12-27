package com.notoplus.feature.tasks

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoInputField
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import uniffi.notoplus_mobile_ffi.TaskRowDto
import kotlin.math.cos
import kotlin.math.sin

private const val ARC_START_DEG = 135f
private const val ARC_SWEEP_DEG = 270f

@Composable
internal fun PomodoroArcClock(
    clockText: String,
    statusText: String,
    progress: Float,
    isFocusMode: Boolean,
    isIdle: Boolean,
) {
    val c = NotoThemeTokens.colors
    val arcStart = if (isFocusMode) c.priorityHigh else c.success
    val arcEnd = if (isFocusMode) c.warning else c.info
    val trackColor = c.surfaceSecondary
    val dotRingColor = c.surface

    Box(modifier = Modifier.size(248.dp), contentAlignment = Alignment.Center) {
        Canvas(modifier = Modifier.fillMaxSize().padding(18.dp)) {
            val strokeW = 14.dp.toPx()
            val inset = strokeW / 2f
            val arcSize = Size(size.width - strokeW, size.height - strokeW)
            val topLeft = Offset(inset, inset)
            drawArc(
                color = trackColor,
                startAngle = ARC_START_DEG,
                sweepAngle = ARC_SWEEP_DEG,
                useCenter = false,
                topLeft = topLeft,
                size = arcSize,
                style = Stroke(width = strokeW, cap = StrokeCap.Round),
            )
            val activeSweep = (ARC_SWEEP_DEG * progress).coerceAtLeast(if (isIdle) 0f else 2f)
            if (activeSweep > 0f) {
                drawArc(
                    brush = Brush.linearGradient(listOf(arcStart, arcEnd)),
                    startAngle = ARC_START_DEG,
                    sweepAngle = activeSweep,
                    useCenter = false,
                    topLeft = topLeft,
                    size = arcSize,
                    style = Stroke(width = strokeW, cap = StrokeCap.Round),
                )
            }
            val thumbAngleRad = Math.toRadians((ARC_START_DEG + activeSweep).toDouble())
            val radius = arcSize.width / 2f
            val cx = size.width / 2f + radius * cos(thumbAngleRad).toFloat()
            val cy = size.height / 2f + radius * sin(thumbAngleRad).toFloat()
            drawCircle(color = dotRingColor, radius = 13.dp.toPx(), center = Offset(cx, cy))
            drawCircle(color = arcStart, radius = 7.dp.toPx(), center = Offset(cx, cy))
        }

        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(clockText, color = c.textPrimary, fontSize = 46.sp, fontWeight = FontWeight.Bold)
            Text(statusText, color = c.textMuted, fontSize = 14.sp, fontWeight = FontWeight.Medium)
        }
    }
}

@Composable
internal fun PomodoroTaskPickerSheet(
    tasks: List<TaskRowDto>,
    selectedTaskId: String?,
    onSelect: (TaskRowDto?) -> Unit,
    onDismiss: () -> Unit,
) {
    val s = LocalNotoStrings.current
    var query by remember { mutableStateOf("") }
    val filtered = remember(tasks, query) {
        val q = query.trim().lowercase()
        if (q.isEmpty()) tasks else tasks.filter { it.title.lowercase().contains(q) }
    }
    V1OptionSheet(title = s.pomodoroPickTaskTitle, onDismiss = onDismiss, scrollable = true) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            NotoInputField(query, { query = it }, s.searchPlaceholder, showClearButton = true)
            NotoListItem(title = s.pomodoroFreeFocus, selected = selectedTaskId == null, onClick = { onSelect(null) })
            for (row in filtered.take(40)) {
                NotoDivider()
                NotoListItem(
                    title = row.title,
                    subtitle = listOf(row.dateLabel, row.timeLabel).filter { it.isNotBlank() }.joinToString(" · ").ifBlank { null },
                    selected = row.sourceTaskId == selectedTaskId,
                    onClick = { onSelect(row) },
                )
            }
        }
    }
}
