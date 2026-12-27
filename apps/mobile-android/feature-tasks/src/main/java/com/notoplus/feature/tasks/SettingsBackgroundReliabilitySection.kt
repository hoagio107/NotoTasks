package com.notoplus.feature.tasks

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Alarm
import androidx.compose.material.icons.rounded.BatteryAlert
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Fullscreen
import androidx.compose.material.icons.rounded.HourglassDisabled
import androidx.compose.material.icons.rounded.Notifications
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material.icons.rounded.RocketLaunch
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.app.NotificationManagerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoCard
import com.notoplus.core.ui.components.NotoIconBadge
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoSettingsDivider
import com.notoplus.core.ui.components.NotoSettingsGroup
import com.notoplus.core.ui.components.NotoSettingsRow
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.launch

@Composable
internal fun SettingsReliabilityPage(
    scheduledAlarms: Int,
    onAlarmsResynced: (Int) -> Unit,
    onToast: (String) -> Unit,
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val scope = rememberCoroutineScope()
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current

    var notifGranted by remember { mutableStateOf(NotificationManagerCompat.from(context).areNotificationsEnabled()) }
    var exactGranted by remember { mutableStateOf(AlarmSyncCoordinator.canScheduleExactAlarms(context)) }
    var fullScreenGranted by remember { mutableStateOf(AlarmSyncCoordinator.canUseFullScreenIntent(context)) }
    var ignoringBattery by remember { mutableStateOf(AlarmReliabilityHelper.isIgnoringBatteryOptimizations(context)) }
    var highPriorityReminders by remember { mutableStateOf(AlarmReliabilityHelper.readHighPriorityReminders(context)) }

    DisposableEffect(lifecycleOwner) {
        val obs = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                notifGranted = NotificationManagerCompat.from(context).areNotificationsEnabled()
                exactGranted = AlarmSyncCoordinator.canScheduleExactAlarms(context)
                fullScreenGranted = AlarmSyncCoordinator.canUseFullScreenIntent(context)
                ignoringBattery = AlarmReliabilityHelper.isIgnoringBatteryOptimizations(context)
            }
        }
        lifecycleOwner.lifecycle.addObserver(obs)
        onDispose { lifecycleOwner.lifecycle.removeObserver(obs) }
    }

    fun triggerResync(showToast: Boolean) {
        scope.launch {
            val count = NotoCoreRuntime.onIo {
                AlarmSyncCoordinator.syncFromRust(context)
                AlarmSyncCoordinator.scheduledCount(context)
            }
            onAlarmsResynced(count)
            if (showToast) onToast(s.reliabilityResyncDoneToast)
        }
    }

    val allHealthy = notifGranted && exactGranted && ignoringBattery

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 10.dp, bottom = 36.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item {
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                NotoCard(contentPadding = PaddingValues(14.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        NotoIconBadge(
                            icon = if (allHealthy) Icons.Rounded.CheckCircle else Icons.Rounded.Warning,
                            tint = if (allHealthy) c.success else c.warning,
                            size = 42.dp,
                            iconSize = 22.dp,
                        )
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = if (allHealthy) s.settingsHealthOkTitle else s.settingsHealthWarnTitle,
                                color = c.textPrimary,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Text(
                                text = if (allHealthy) s.settingsHealthOkDesc else s.settingsHealthWarnDesc,
                                color = c.textMuted,
                                fontSize = 12.sp,
                                lineHeight = 16.sp,
                            )
                        }
                        NotoBadge("$scheduledAlarms", if (allHealthy) c.success else c.primary)
                    }
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.settingsGroupPermissions) {
                PermissionTileRow(s.permissionNotifications, Icons.Rounded.Notifications, notifGranted) {
                    runCatching {
                        context.startActivity(
                            Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName),
                        )
                    }
                }
                NotoSettingsDivider()
                PermissionTileRow(s.permissionExactAlarm, Icons.Rounded.Alarm, exactGranted) {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                        runCatching {
                            context.startActivity(
                                Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:${context.packageName}")),
                            )
                        }
                    }
                }
                NotoSettingsDivider()
                PermissionTileRow(s.permissionFullScreen, Icons.Rounded.Fullscreen, fullScreenGranted) {
                    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
                        runCatching {
                            context.startActivity(
                                Intent(Settings.ACTION_MANAGE_APP_USE_FULL_SCREEN_INTENT, Uri.parse("package:${context.packageName}")),
                            )
                        }
                    }
                }
            }
        }

        item {
            NotoSettingsGroup(title = s.reliabilitySectionTitle) {
                NotoSettingsRow(
                    title = s.reliabilityBatteryTitle,
                    subtitle = s.reliabilityBatteryDesc,
                    icon = if (ignoringBattery) Icons.Rounded.BatteryChargingFull else Icons.Rounded.BatteryAlert,
                    iconTint = if (ignoringBattery) c.success else c.destructive,
                    trailingContent = {
                        if (ignoringBattery) {
                            NotoBadge(s.reliabilityBatteryUnrestricted, c.success)
                        } else {
                            NotoSecondaryButton(s.reliabilityBatteryFixAction, { AlarmReliabilityHelper.openIgnoreBatteryOptimization(context) })
                        }
                    },
                    onClick = if (!ignoringBattery) ({ AlarmReliabilityHelper.openIgnoreBatteryOptimization(context) }) else null,
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.reliabilityHibernationTitle,
                    subtitle = s.reliabilityHibernationDesc,
                    icon = Icons.Rounded.HourglassDisabled,
                    iconTint = c.primary,
                    hasChevron = true,
                    onClick = { AlarmReliabilityHelper.openUnusedAppRestrictionsSettings(context) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.reliabilityAutoStartTitle,
                    subtitle = s.reliabilityAutoStartDesc,
                    icon = Icons.Rounded.RocketLaunch,
                    iconTint = c.warning,
                    hasChevron = true,
                    onClick = { AlarmReliabilityHelper.openOemAutoStartSettings(context) },
                )
                NotoSettingsDivider()
                NotoSettingsRow(
                    title = s.reliabilityHighPriorityTitle,
                    subtitle = s.reliabilityHighPriorityDesc,
                    icon = Icons.Rounded.NotificationsActive,
                    iconTint = if (highPriorityReminders) c.warning else c.textMuted,
                    trailingContent = {
                        Switch(checked = highPriorityReminders, onCheckedChange = { v ->
                            highPriorityReminders = v
                            AlarmReliabilityHelper.saveHighPriorityReminders(context, v)
                            triggerResync(showToast = false)
                        })
                    },
                    onClick = {
                        val v = !highPriorityReminders
                        highPriorityReminders = v
                        AlarmReliabilityHelper.saveHighPriorityReminders(context, v)
                        triggerResync(showToast = false)
                    },
                )
            }
        }

        item {
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                NotoSecondaryButton(
                    text = s.reliabilityResyncButton,
                    icon = Icons.Rounded.Sync,
                    onClick = { triggerResync(showToast = true) },
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        }
    }
}

@Composable
private fun PermissionTileRow(
    label: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    granted: Boolean,
    onOpenSettings: () -> Unit,
) {
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current
    NotoSettingsRow(
        title = label,
        icon = icon,
        iconTint = if (granted) c.success else c.warning,
        trailingContent = {
            if (granted) NotoBadge(s.permissionGranted, c.success) else NotoSecondaryButton(s.openSettingsAction, onOpenSettings)
        },
        onClick = if (!granted) onOpenSettings else null,
    )
}
