package com.notoplus.feature.tasks

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.BatteryAlert
import androidx.compose.material.icons.rounded.BatteryChargingFull
import androidx.compose.material.icons.rounded.HourglassDisabled
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material.icons.rounded.RocketLaunch
import androidx.compose.material.icons.rounded.Sync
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.notoplus.core.rust.NotoCoreRuntime
import com.notoplus.core.ui.components.NotoBadge
import com.notoplus.core.ui.components.NotoDivider
import com.notoplus.core.ui.components.NotoListItem
import com.notoplus.core.ui.components.NotoSecondaryButton
import com.notoplus.core.ui.components.NotoV1SectionHeader
import com.notoplus.core.ui.i18n.LocalNotoStrings
import com.notoplus.core.ui.theme.NotoThemeTokens
import com.notoplus.feature.alarm.AlarmReliabilityHelper
import com.notoplus.feature.alarm.AlarmSyncCoordinator
import kotlinx.coroutines.launch

@Composable
internal fun SettingsBackgroundReliabilitySection(
    onAlarmsResynced: (Int) -> Unit,
    onToast: (String) -> Unit,
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val scope = rememberCoroutineScope()
    val c = NotoThemeTokens.colors
    val s = LocalNotoStrings.current

    var ignoringBattery by remember { mutableStateOf(AlarmReliabilityHelper.isIgnoringBatteryOptimizations(context)) }
    var highPriorityReminders by remember { mutableStateOf(AlarmReliabilityHelper.readHighPriorityReminders(context)) }

    DisposableEffect(lifecycleOwner) {
        val obs = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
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

    NotoV1SectionHeader(s.reliabilitySectionTitle, dotColor = if (ignoringBattery) c.success else c.destructive)
    NotoListItem(
        title = s.reliabilityHighPriorityTitle,
        subtitle = s.reliabilityHighPriorityDesc,
        leadingIcon = Icons.Rounded.NotificationsActive,
        leadingTint = if (highPriorityReminders) c.warning else c.textMuted,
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
    NotoDivider()
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(s.reliabilityBatteryTitle, color = c.textPrimary, fontSize = 14.sp)
            Text(s.reliabilityBatteryDesc, color = c.textMuted, fontSize = 12.sp)
        }
        if (ignoringBattery) {
            NotoBadge(s.reliabilityBatteryUnrestricted, c.success)
        } else {
            NotoSecondaryButton(
                text = s.reliabilityBatteryFixAction,
                icon = Icons.Rounded.BatteryAlert,
                onClick = { AlarmReliabilityHelper.openIgnoreBatteryOptimization(context) },
            )
        }
    }
    NotoDivider()
    NotoListItem(
        title = s.reliabilityHibernationTitle,
        subtitle = s.reliabilityHibernationDesc,
        leadingIcon = if (ignoringBattery) Icons.Rounded.BatteryChargingFull else Icons.Rounded.HourglassDisabled,
        leadingTint = c.primary,
        hasChevron = true,
        onClick = { AlarmReliabilityHelper.openUnusedAppRestrictionsSettings(context) },
    )
    NotoDivider()
    NotoListItem(
        title = s.reliabilityAutoStartTitle,
        subtitle = s.reliabilityAutoStartDesc,
        leadingIcon = Icons.Rounded.RocketLaunch,
        leadingTint = c.warning,
        hasChevron = true,
        onClick = { AlarmReliabilityHelper.openOemAutoStartSettings(context) },
    )
    NotoDivider()
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 10.dp)) {
        NotoSecondaryButton(
            text = s.reliabilityResyncButton,
            icon = Icons.Rounded.Sync,
            onClick = { triggerResync(showToast = true) },
            modifier = Modifier.fillMaxWidth(),
        )
    }
}
