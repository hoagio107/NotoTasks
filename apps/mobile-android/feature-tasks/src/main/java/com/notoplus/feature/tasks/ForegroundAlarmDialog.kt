package com.notoplus.feature.tasks

import android.content.Intent
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Snooze
import androidx.compose.material3.Icon
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmActionReceiver
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.alarm.RingingAlarmEvent
import kotlinx.coroutines.delay

private const val CLOCK_TICK_MS = 10_000L

@Composable
internal fun ForegroundAlarmDialog(event: RingingAlarmEvent) {
    val ctx = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var nowMs by remember(event.alarmId) { mutableLongStateOf(System.currentTimeMillis()) }

    LaunchedEffect(event.alarmId) {
        while (true) {
            delay(CLOCK_TICK_MS)
            nowMs = System.currentTimeMillis()
        }
    }

    val pulse by rememberInfiniteTransition(label = "alarm_pulse").animateFloat(
        initialValue = 0.94f,
        targetValue = 1.08f,
        animationSpec = infiniteRepeatable(animation = tween(650), repeatMode = RepeatMode.Reverse),
        label = "alarm_scale",
    )

    fun sendAlarmAction(action: String) {
        AlarmSyncCoordinator.clearRingingAlarm(event.alarmId)
        val intent = Intent(ctx, AlarmActionReceiver::class.java).apply {
            this.action = action
            putExtra("ALARM_ID", event.alarmId)
            putExtra("ALARM_TITLE", event.title)
            putExtra("IS_ALARM", true)
            putExtra("RINGTONE_URI", event.ringtoneUri)
            putExtra("SNOOZE_MINUTES", event.snoozeMinutes)
        }
        ctx.sendBroadcast(intent)
    }

    Dialog(
        onDismissRequest = { sendAlarmAction(AlarmActionReceiver.ACTION_SNOOZE) },
        properties = DialogProperties(dismissOnBackPress = true, dismissOnClickOutside = false),
    ) {
        Surface(
            color = c.popover,
            shape = RoundedCornerShape(24.dp),
            tonalElevation = 8.dp,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(22.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(64.dp)
                        .scale(pulse)
                        .clip(CircleShape)
                        .background(c.warning.copy(alpha = 0.16f)),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(Icons.Rounded.Alarm, contentDescription = null, tint = c.warning, modifier = Modifier.size(34.dp))
                }
                Text(
                    text = TaskDateHelpers.formatTimeHm(nowMs),
                    color = c.primary,
                    fontSize = 36.sp,
                    fontWeight = FontWeight.Bold,
                )
                Text(
                    text = s.alarmRingingNow,
                    color = c.textMuted,
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                )
                Text(
                    text = event.title,
                    color = c.textPrimary,
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Bold,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.padding(bottom = 6.dp),
                )
                AlarmDialogActionButton(
                    label = s.alarmCompleteTask,
                    icon = Icons.Rounded.CheckCircle,
                    container = c.success,
                    content = c.onPrimary,
                    onClick = { sendAlarmAction(AlarmActionReceiver.ACTION_COMPLETE) },
                )
                AlarmDialogActionButton(
                    label = s.alarmDismiss,
                    icon = Icons.Rounded.Close,
                    container = c.destructive,
                    content = c.onPrimary,
                    onClick = { sendAlarmAction(AlarmActionReceiver.ACTION_DISMISS) },
                )
                AlarmDialogActionButton(
                    label = "${s.alarmSnooze10m} (${event.snoozeMinutes}m)",
                    icon = Icons.Rounded.Snooze,
                    container = c.surfaceSecondary,
                    content = c.textPrimary,
                    onClick = { sendAlarmAction(AlarmActionReceiver.ACTION_SNOOZE) },
                )
            }
        }
    }
}

@Composable
private fun AlarmDialogActionButton(
    label: String,
    icon: ImageVector,
    container: Color,
    content: Color,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(container)
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center,
    ) {
        Icon(icon, contentDescription = null, tint = content, modifier = Modifier.size(18.dp))
        Text(
            text = label,
            color = content,
            fontSize = 15.sp,
            fontWeight = FontWeight.SemiBold,
            modifier = Modifier.padding(start = 8.dp),
        )
    }
}
