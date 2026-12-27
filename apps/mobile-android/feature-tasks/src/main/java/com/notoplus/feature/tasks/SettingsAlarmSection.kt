package com.notoplus.feature.tasks

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.app.NotificationManagerCompat
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.QuickNotifManager
import com.notoplus.feature.widget.QuickVoiceActivity

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SettingsAlarmAndVoiceSection(
    scheduledAlarms: Int,
    onToast: (String) -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var defaultAlarm by remember { mutableStateOf(AlarmSyncCoordinator.readDefaultAlarmEnabled(context)) }
    var defaultSnooze by remember { mutableIntStateOf(AlarmSyncCoordinator.readDefaultSnoozeMinutes(context)) }
    var ringtoneTitle by remember { mutableStateOf(AlarmSyncCoordinator.readDefaultRingtoneTitle(context)) }
    var ringtoneUri by remember { mutableStateOf(AlarmSyncCoordinator.readDefaultRingtoneUri(context)) }
    var ringtoneSheetOpen by remember { mutableStateOf(false) }
    var quickNotifEnabled by remember { mutableStateOf(QuickNotifManager.isEnabled(context)) }
    var quickNotifResurface by remember { mutableIntStateOf(QuickNotifManager.readResurfaceMinutes(context)) }

    val notifGranted = NotificationManagerCompat.from(context).areNotificationsEnabled()
    val exactGranted = AlarmSyncCoordinator.canScheduleExactAlarms(context)
    val fullScreenGranted = AlarmSyncCoordinator.canUseFullScreenIntent(context)

    NotoV1SectionHeader(s.permissionsSection, count = scheduledAlarms, dotColor = c.warning)
    NotoListItem(
        title = s.alarmDefaultToggle,
        subtitle = s.alarmDefaultDesc,
        leadingIcon = Icons.Rounded.Alarm,
        leadingTint = if (defaultAlarm) c.warning else c.textMuted,
        trailingContent = {
            Switch(checked = defaultAlarm, onCheckedChange = { v ->
                defaultAlarm = v
                AlarmSyncCoordinator.saveDefaultAlarmEnabled(context, v)
            })
        },
        onClick = {
            val v = !defaultAlarm
            defaultAlarm = v
            AlarmSyncCoordinator.saveDefaultAlarmEnabled(context, v)
        },
    )
    NotoDivider()
    NotoListItem(
        title = s.alarmRingtoneLabel,
        subtitle = ringtoneTitle ?: s.alarmRingtoneSystemDefault,
        leadingIcon = Icons.Rounded.MusicNote,
        leadingTint = c.primary,
        hasChevron = true,
        onClick = { ringtoneSheetOpen = true },
    )
    NotoDivider()
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(s.alarmSnooze10m, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.Medium)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            for (mins in listOf(5, 10, 15, 30)) {
                NotoChip("${mins}m", defaultSnooze == mins, onClick = {
                    defaultSnooze = mins
                    AlarmSyncCoordinator.saveDefaultSnoozeMinutes(context, mins)
                })
            }
        }
    }
    NotoDivider()
    NotoListItem(
        title = s.alarmTestButton,
        leadingIcon = Icons.Rounded.NotificationsActive,
        leadingTint = c.warning,
        hasChevron = true,
        onClick = {
            onToast(s.alarmTestTriggeredToast)
            AlarmSyncCoordinator.triggerTestAlarm(context, s.alarmTestButton)
        },
    )
    NotoDivider()
    NotoListItem(
        title = s.voiceTestButton,
        leadingIcon = Icons.Rounded.Mic,
        leadingTint = c.primary,
        hasChevron = true,
        onClick = {
            runCatching { context.startActivity(Intent(context, QuickVoiceActivity::class.java)) }
        },
    )
    NotoDivider()
    NotoListItem(
        title = s.quickNotifTitle,
        subtitle = s.quickNotifDesc,
        leadingIcon = Icons.Rounded.NotificationsActive,
        leadingTint = if (quickNotifEnabled) c.primary else c.textMuted,
        trailingContent = {
            Switch(checked = quickNotifEnabled, onCheckedChange = { v ->
                quickNotifEnabled = v
                QuickNotifManager.setEnabled(context, v)
            })
        },
        onClick = {
            val v = !quickNotifEnabled
            quickNotifEnabled = v
            QuickNotifManager.setEnabled(context, v)
        },
    )
    if (quickNotifEnabled) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(s.quickNotifResurfaceLabel, color = c.textMuted, fontSize = 13.sp, fontWeight = FontWeight.Medium)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (mins in listOf(0, 5, 15, 30, 60)) {
                    val label = if (mins == 0) s.quickNotifOff else "${mins}m"
                    NotoChip(label, quickNotifResurface == mins, onClick = {
                        quickNotifResurface = mins
                        QuickNotifManager.setResurfaceMinutes(context, mins)
                    })
                }
            }
        }
    }
    NotoDivider()
    PermissionStatusRowV1(s.permissionNotifications, notifGranted) {
        runCatching {
            context.startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName))
        }
    }
    NotoDivider()
    PermissionStatusRowV1(s.permissionExactAlarm, exactGranted) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            runCatching { context.startActivity(Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:${context.packageName}"))) }
        }
    }
    NotoDivider()
    PermissionStatusRowV1(s.permissionFullScreen, fullScreenGranted) {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            runCatching { context.startActivity(Intent(Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT, Uri.parse("package:${context.packageName}"))) }
        }
    }

    if (ringtoneSheetOpen) {
        RingtonePickerSheet(
            selectedUri = ringtoneUri,
            onSelect = { uri, title ->
                ringtoneUri = uri
                ringtoneTitle = title
                AlarmSyncCoordinator.saveDefaultRingtone(context, uri, title)
                ringtoneSheetOpen = false
            },
            onDismiss = { ringtoneSheetOpen = false },
        )
    }
}

@Composable
internal fun RingtonePickerSheet(
    selectedUri: String?,
    onSelect: (String?, String?) -> Unit,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    var items by remember { mutableStateOf<List<Pair<String, String>>>(emptyList()) }
    var playingUri by remember { mutableStateOf<String?>(null) }

    LaunchedEffect(Unit) {
        items = NotoCoreRuntime.onIo { AlarmSyncCoordinator.listAlarmRingtones(context) }
    }
    DisposableEffect(Unit) {
        onDispose { AlarmSyncCoordinator.stopPreview() }
    }

    V1OptionSheet(title = s.alarmRingtoneLabel, onDismiss = onDismiss, scrollable = true) {
        NotoListItem(
            title = s.alarmRingtoneSystemDefault,
            selected = selectedUri.isNullOrBlank(),
            trailingContent = {
                NotoActionIconBtn(
                    icon = if (playingUri == "") Icons.AutoMirrored.Rounded.VolumeOff else Icons.AutoMirrored.Rounded.VolumeUp,
                    contentDescription = null,
                    tone = c.primary,
                    onClick = {
                        if (playingUri == "") {
                            AlarmSyncCoordinator.stopPreview(); playingUri = null
                        } else {
                            AlarmSyncCoordinator.previewRingtone(context, null); playingUri = ""
                        }
                    },
                )
            },
            onClick = { onSelect(null, null) },
        )
        for ((title, uri) in items) {
            NotoDivider()
            val isPlaying = playingUri == uri
            NotoListItem(
                title = title,
                selected = selectedUri == uri,
                trailingContent = {
                    NotoActionIconBtn(
                        icon = if (isPlaying) Icons.AutoMirrored.Rounded.VolumeOff else Icons.AutoMirrored.Rounded.VolumeUp,
                        contentDescription = null,
                        tone = if (isPlaying) c.warning else c.primary,
                        onClick = {
                            if (isPlaying) {
                                AlarmSyncCoordinator.stopPreview(); playingUri = null
                            } else {
                                AlarmSyncCoordinator.previewRingtone(context, uri); playingUri = uri
                            }
                        },
                    )
                },
                onClick = { onSelect(uri, title) },
            )
        }
    }
}

@Composable
private fun PermissionStatusRowV1(label: String, granted: Boolean, onOpenSettings: () -> Unit) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(label, color = c.textPrimary, fontSize = 14.sp, modifier = Modifier.weight(1f))
        if (granted) NotoBadge(s.permissionGranted, c.success) else NotoSecondaryButton(s.openSettingsAction, onOpenSettings)
    }
}
