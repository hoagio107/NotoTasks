package com.notoplus.feature.tasks

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Pause
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.TaskAlt
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoEmptyState
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSegmentedControl
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.components.NotoV1SubHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.PomodoroEngine
import com.notoplus.feature.alarm.PomodoroMode
import com.notoplus.feature.alarm.PomodoroStatus
import kotlinx.coroutines.delay

private const val POMODORO_TICK_MS = 250L

@Composable
internal fun PomodoroScreen(
    state: TasksUiState,
    vm: TasksViewModel,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    val pomo by PomodoroEngine.state.collectAsStateWithLifecycle()
    val sessions by PomodoroEngine.sessions.collectAsStateWithLifecycle()
    var nowMs by remember { mutableLongStateOf(System.currentTimeMillis()) }
    var taskPickerOpen by remember { mutableStateOf(false) }

    LaunchedEffect(Unit) { PomodoroEngine.ensureLoaded(context) }
    LaunchedEffect(pomo.status, pomo.endAtMs) {
        if (pomo.status != PomodoroStatus.RUNNING) return@LaunchedEffect
        while (true) {
            val curNow = System.currentTimeMillis()
            nowMs = curNow
            if (pomo.endAtMs in 1L..curNow) {
                PomodoroEngine.handleTimerFinished(context, postNotification = true)
                break
            }
            delay(POMODORO_TICK_MS)
        }
    }

    val remaining = pomo.effectiveRemainingSeconds(nowMs)
    val progress = pomo.progressFraction(nowMs)
    val clockText = "%02d:%02d".format(remaining / 60, remaining % 60)
    val statusText = when {
        pomo.status == PomodoroStatus.PAUSED -> s.pomodoroPaused
        pomo.status == PomodoroStatus.RUNNING && pomo.mode == PomodoroMode.FOCUS -> s.pomodoroRunning
        pomo.status == PomodoroStatus.RUNNING -> s.pomodoroBreakRunning
        else -> s.pomodoroReady
    }
    val modes = listOf(PomodoroMode.FOCUS, PomodoroMode.SHORT_BREAK, PomodoroMode.LONG_BREAK)
    val todayMs = remember { TaskDateHelpers.localMidnightMs() }
    val todaySessions = remember(sessions, todayMs) { sessions.filter { TaskDateHelpers.isSameLocalDay(it.endedAtMs, todayMs) } }
    val todayMinutes = remember(todaySessions) { todaySessions.sumOf { it.durationMinutes } }

    Column(Modifier.fillMaxSize()) {
        NotoV1SubHeader(
            title = s.tabPomodoro,
            subtitle = "${s.pomodoroTodayFocus}: ${todayMinutes}m · ${todaySessions.size} ${s.pomodoroSessionsUnit}",
            onBack = { vm.selectTab(TasksTab.WORKSPACE) },
        )
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 10.dp, bottom = 36.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            item {
                NotoSegmentedControl(
                    labels = listOf(s.pomodoroFocusMode, s.pomodoroShortBreak, s.pomodoroLongBreak),
                    selectedIndex = modes.indexOf(pomo.mode).coerceAtLeast(0),
                    onSelect = { PomodoroEngine.selectMode(context, modes[it]) },
                    modifier = Modifier.fillMaxWidth(),
                )
            }

            if (pomo.mode == PomodoroMode.FOCUS && pomo.status == PomodoroStatus.IDLE) {
                item {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally)) {
                        for (mins in listOf(15, 25, 45, 60)) {
                            NotoChip("${mins}m", pomo.focusMinutes == mins, { PomodoroEngine.setFocusMinutes(context, mins) })
                        }
                    }
                }
            }

            item {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    PomodoroArcClock(
                        clockText = clockText,
                        statusText = statusText,
                        progress = progress,
                        isFocusMode = pomo.mode == PomodoroMode.FOCUS,
                        isIdle = pomo.status == PomodoroStatus.IDLE,
                    )

                    Box(
                        modifier = Modifier
                            .clip(RoundedCornerShape(999.dp))
                            .background(c.surfaceSecondary)
                            .padding(horizontal = 16.dp, vertical = 7.dp),
                    ) {
                        Text(
                            text = "${s.pomodoroStayFocusPrefix} ${pomo.modeDurationMinutes()} ${s.pomodoroStayFocusSuffix}",
                            color = c.textMuted,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.Medium,
                        )
                    }

                    Row(
                        modifier = Modifier
                            .clip(RoundedCornerShape(999.dp))
                            .background(c.surface)
                            .border(1.dp, c.border, RoundedCornerShape(999.dp))
                            .padding(horizontal = 14.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(18.dp),
                    ) {
                        Box(
                            modifier = Modifier.size(48.dp).clip(CircleShape).background(c.surfaceSecondary).clickable { PomodoroEngine.reset(context) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(Icons.Rounded.Refresh, contentDescription = s.pomodoroReset, tint = c.textPrimary, modifier = Modifier.size(22.dp))
                        }
                        Box(
                            modifier = Modifier.size(62.dp).clip(CircleShape).background(c.primary).clickable {
                                if (pomo.status == PomodoroStatus.RUNNING) PomodoroEngine.pause(context) else PomodoroEngine.startOrResume(context)
                            },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (pomo.status == PomodoroStatus.RUNNING) Icons.Rounded.Pause else Icons.Rounded.PlayArrow,
                                contentDescription = if (pomo.status == PomodoroStatus.RUNNING) s.pomodoroPause else s.pomodoroStart,
                                tint = c.onPrimary,
                                modifier = Modifier.size(30.dp),
                            )
                        }
                        Box(
                            modifier = Modifier.size(48.dp).clip(CircleShape).background(c.surfaceSecondary).clickable { PomodoroEngine.skipToNextMode(context) },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(Icons.Rounded.SkipNext, contentDescription = s.pomodoroSkip, tint = c.textPrimary, modifier = Modifier.size(22.dp))
                        }
                    }
                }
            }

            item {
                NotoCard(onClick = { taskPickerOpen = true }, contentPadding = PaddingValues(14.dp)) {
                    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        Icon(Icons.Rounded.TaskAlt, contentDescription = null, tint = if (pomo.attachedTaskTitle != null) c.primary else c.textMuted, modifier = Modifier.size(20.dp))
                        Text(
                            text = pomo.attachedTaskTitle ?: s.pomodoroAttachTask,
                            color = if (pomo.attachedTaskTitle != null) c.textPrimary else c.textMuted,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.Medium,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                        if (pomo.attachedTaskId != null) {
                            NotoActionIconBtn(Icons.Rounded.Close, s.clear, tone = c.textMuted, onClick = { PomodoroEngine.attachTask(context, null, null) })
                        }
                    }
                }
            }

            item {
                NotoV1SectionHeader(s.pomodoroHistoryTitle, count = sessions.size, dotColor = c.priorityHigh)
            }

            if (sessions.isEmpty()) {
                item { NotoEmptyState(Icons.Rounded.Timer, s.pomodoroHistoryEmpty) }
            } else {
                itemsIndexed(sessions.take(30), key = { _, rec -> rec.id }) { idx, rec ->
                    if (idx > 0) NotoDivider()
                    val timeStr = "${TaskDateHelpers.formatDate(rec.endedAtMs, state.dateFormat)} · ${TaskDateHelpers.formatTimeHm(rec.endedAtMs)}"
                    NotoListItem(
                        title = rec.taskTitle ?: s.pomodoroFreeFocus,
                        subtitle = timeStr,
                        leadingIcon = Icons.Rounded.Timer,
                        leadingTint = c.priorityHigh,
                        trailingContent = {
                            NotoBadge("${rec.durationMinutes}m", c.primary)
                            Spacer(Modifier.size(4.dp))
                            NotoActionIconBtn(Icons.Rounded.DeleteOutline, s.delete, tone = c.textMuted, onClick = { PomodoroEngine.deleteSession(context, rec.id) })
                        },
                    )
                }
            }
        }
    }

    if (taskPickerOpen) {
        PomodoroTaskPickerSheet(
            tasks = state.activeTasks.filterNot { it.completed || it.cancelled },
            selectedTaskId = pomo.attachedTaskId,
            onSelect = { row ->
                PomodoroEngine.attachTask(context, row?.sourceTaskId, row?.title)
                taskPickerOpen = false
            },
            onDismiss = { taskPickerOpen = false },
        )
    }
}
