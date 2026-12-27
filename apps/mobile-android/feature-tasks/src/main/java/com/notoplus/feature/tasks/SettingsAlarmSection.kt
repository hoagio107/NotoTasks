package com.notoplus.feature.tasks

import android.content.Intent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.VolumeOff
import androidx.compose.material.icons.automirrored.rounded.VolumeUp
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.Mic
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material.icons.rounded.PushPin
import androidx.compose.material3.Switch
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoActionIconBtn
import com.notoplus.core.ui.components.NotoChip
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSettingsControlBlock
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import com.notoplus.feature.widget.QuickNotifManager
import com.notoplus.feature.widget.QuickVoiceActivity

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SettingsAlarmsPage(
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

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item {
            NotoSettingsGroup(title = s.alarmBadge) {
                NotoSettingsRow(
                    title = s.alarmDefaultToggle,
                    subtitle = s.alarmDefaultDesc,
                    icon = Icons.Rounded.Alarm,
                    iconTint = if (defaultAlarm) c.warning else c.textMuted,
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
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.alarmRingtoneLabel,
                    subtitle = ringtoneTitle ?: s.alarmRingtoneSystemDefault,
                    icon = Icons.Rounded.MusicNote,
                    iconTint = c.primary,
                    hasChevron = true,
                    onClick = { ringtoneSheetOpen = true },
                )
                NotoSettingsDivider(insetStart = 14.dp)
                NotoSettingsControlBlock(label = s.alarmSnooze10m) {
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        for (mins in listOf(5, 10, 15, 30)) {
                            NotoChip("${mins}m", defaultSnooze == mins, onClick = {
                                defaultSnooze = mins
                                AlarmSyncCoordinator.saveDefaultSnoozeMinutes(context, mins)
                            })
                        }
                    }
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.quickNotifTitle) {
                NotoSettingsRow(
                    title = s.quickNotifTitle,
                    subtitle = s.quickNotifDesc,
                    icon = Icons.Rounded.PushPin,
                    iconTint = if (quickNotifEnabled) c.primary else c.textMuted,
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
                    NotoSettingsDivider(insetStart = 14.dp)
                    NotoSettingsControlBlock(label = s.quickNotifResurfaceLabel) {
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
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsGroupQuickTests) {
                NotoSettingsRow(
                    title = s.alarmTestButton,
                    icon = Icons.Rounded.NotificationsActive,
                    iconTint = c.warning,
                    hasChevron = true,
                    onClick = {
                        onToast(s.alarmTestTriggeredToast)
                        AlarmSyncCoordinator.triggerTestAlarm(context, s.alarmTestButton)
                    },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.voiceTestButton,
                    icon = Icons.Rounded.Mic,
                    iconTint = c.primary,
                    hasChevron = true,
                    onClick = {
                        runCatching { context.startActivity(Intent(context, QuickVoiceActivity::class.java)) }
                    },
                )
            }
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
